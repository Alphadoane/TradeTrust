from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field
import joblib
import pandas as pd
import numpy as np
import os

app = FastAPI(
    title="TradeTrust AI Risk Engine",
    description="Layer 2 Microservice for anomaly detection and merchant risk scoring.",
    version="1.0.0"
)

from stable_baselines3 import PPO
from state_manager import registry

# Global variables to hold the loaded model and constants
model_pipeline = None
norm_constants = {}
rl_model = None

@app.on_event("startup")
def load_model():
    global model_pipeline, norm_constants, rl_model
    model_path = "models/isolation_forest.joblib"
    norm_path = "models/normalization.joblib"
    rl_path = "models/ppo_merchant_rl.zip"
    
    if os.path.exists(model_path) and os.path.exists(norm_path):
        model_pipeline = joblib.load(model_path)
        norm_constants = joblib.load(norm_path)
        print("Model and normalization constants loaded successfully.")
    else:
        print("WARNING: Model files not found. Ensure train_model.py has been run.")

    if os.path.exists(rl_path):
        try:
            rl_model = PPO.load(rl_path)
            print("RL Action model loaded successfully.")
        except Exception as e:
            print(f"WARNING: Failed to load active RL model: {e}")
            
            # Auto-fallback safely if enabled in a real system:
            print("WARNING: Attempting auto-fallback to stable...")
            try:
                registry.rollback_to_stable()
                rl_model = PPO.load(rl_path)
                print("RL Action model recovered using stable checkpoint.")
            except Exception as e_fallback:
                print(f"WARNING: Recovery failed: {e_fallback}")
    else:
        print("WARNING: RL model not found. Run rl_agent.py to train it.")

class ScoreRequest(BaseModel):
    merchant_age_days: int = Field(..., ge=0)
    total_transactions: float = Field(..., ge=0.0)
    total_volume_usd: float = Field(..., ge=0.0)
    unique_countries: int = Field(..., ge=1)
    chargeback_rate: float = Field(..., ge=0.0, le=1.0)

from typing import Optional

class ScoreResponse(BaseModel):
    risk_score: float
    risk_level: str
    flags: list[str]
    rl_action: Optional[str] = None

@app.get("/health")
def health_check():
    return {
        "status": "ok", 
        "model_loaded": model_pipeline is not None, 
        "rl_model_loaded": rl_model is not None,
        "registry_status": registry.get_status()
    }

@app.post("/metrics/rollback")
def manual_rollback():
    """Forces the RL agent to rollback to the last known stable state."""
    global rl_model
    try:
        registry.rollback_to_stable()
        # Reload the model into memory
        rl_path = "models/ppo_merchant_rl.zip"
        rl_model = PPO.load(rl_path)
        return {"status": "success", "message": "Successfully rolled back to stable version.", "registry": registry.get_status()}
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))
        
@app.post("/metrics/promote")
def manual_promote():
    """Promotes the current experimental RL agent to stable."""
    try:
        registry.promote_to_stable()
        return {"status": "success", "message": "Successfully promoted current version to stable.", "registry": registry.get_status()}
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@app.post("/score", response_model=ScoreResponse)
def score_merchant(request: ScoreRequest):
    if model_pipeline is None:
        raise HTTPException(status_code=503, detail="Model not loaded. Service unavailable.")
        
    # Convert input to DataFrame for the pipeline
    df = pd.DataFrame([request.model_dump()])
    
    # Get raw decision score
    # Lower value == More anomalous
    raw_score = model_pipeline.decision_function(df)[0]
    
    # Normalize to 0 (Safe) - 100 (High Risk)
    min_score = norm_constants.get("min_score", -0.5)
    max_score = norm_constants.get("max_score", 0.5)
    
    # Clip the raw score just in case we see something further out than training
    raw_score = np.clip(raw_score, min_score, max_score)
    
    # Invert and scale: (max_score - raw_score) / (max_score - min_score) * 100
    normalized_risk = ((max_score - raw_score) / (max_score - min_score)) * 100
    risk_score = min(max(normalized_risk, 0.0), 100.0)
    
    # Determine Level
    if risk_score < 30:
        risk_level = "LOW"
    elif risk_score < 60:
        risk_level = "MEDIUM"
    elif risk_score < 85:
        risk_level = "HIGH"
    else:
        risk_level = "CRITICAL"
        
    # Generate business logic flags for explainability
    flags = []
    if request.chargeback_rate > 0.05:
        flags.append("High Chargeback Rate (>5%)")
    if request.merchant_age_days < 90 and request.total_volume_usd > 500000:
        flags.append("Extremely high volume for young entity (Velocity Attack)")
    if request.unique_countries > 20:
        flags.append("High geographic dispersion across >20 jurisdictions")
        
    if risk_score >= 85 and not flags:
         flags.append("Anomalous multi-dimensional profile (AI Flag)")

    # Call RL Agent for hybrid decision
    rl_action_str = None
    if rl_model is not None:
        obs = np.array([
            request.merchant_age_days,
            request.total_transactions,
            request.total_volume_usd,
            request.unique_countries,
            request.chargeback_rate
        ], dtype=np.float32)
        # Using deterministic=True for the most likely path
        action, _states = rl_model.predict(obs, deterministic=True)
        action_map = {0: "Approve", 1: "Flag", 2: "Block"}
        rl_action_str = action_map.get(int(action), "Unknown")

    return ScoreResponse(
        risk_score=round(risk_score, 2),
        risk_level=risk_level,
        flags=flags,
        rl_action=rl_action_str
    )
