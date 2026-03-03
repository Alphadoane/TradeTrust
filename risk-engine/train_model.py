import pandas as pd
import joblib
import os
from sklearn.ensemble import IsolationForest
from sklearn.preprocessing import StandardScaler
from sklearn.pipeline import Pipeline

def train_model():
    data_path = "data/synthetic_merchants.csv"
    if not os.path.exists(data_path):
        print(f"Error: Dataset not found at {data_path}. Run generate_data.py first.")
        return

    print("Loading data...")
    df = pd.read_csv(data_path)
    
    # Features we will use for unsupervised anomaly detection
    features = [
        "merchant_age_days", 
        "total_transactions", 
        "total_volume_usd", 
        "unique_countries", 
        "chargeback_rate"
    ]
    
    X = df[features]
    
    print("Training Isolation Forest pipeline...")
    # Pipeline: Scale data, then apply Isolation Forest
    pipeline = Pipeline([
        ('scaler', StandardScaler()),
        ('model', IsolationForest(contamination=0.05, random_state=42))
    ])
    
    pipeline.fit(X)
    
    print("Scoring training set directly...")
    # Get anomaly scores (lower is more anomalous, usually < 0)
    decision_scores = pipeline.decision_function(X)
    
    # Normalize scores to a 0-100 "Risk Score" where 100 is maximum risk
    # decision_scores generally range from around -0.5 (most anomalous) to +0.2 (most normal)
    # We invert this: normal (0.2) -> 0 risk. anomalous (-0.5) -> 100 risk
    
    min_score = decision_scores.min()
    max_score = decision_scores.max()
    print(f"Decision score range: Min: {min_score:.4f}, Max: {max_score:.4f}")
    
    # Save the pipeline and the scaling factors needed for risk normalization
    os.makedirs("models", exist_ok=True)
    joblib.dump(pipeline, "models/isolation_forest.joblib")
    
    # Save normalization constants
    norm_constants = {"min_score": float(min_score), "max_score": float(max_score)}
    joblib.dump(norm_constants, "models/normalization.joblib")
    
    print("Model and normalization constants saved to 'models/' directory.")

if __name__ == "__main__":
    train_model()
