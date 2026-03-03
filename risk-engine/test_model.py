import sys
import os

# Ensure the correct path
sys.path.append(os.path.dirname(os.path.abspath(__file__)))

from main import load_model, score_merchant, ScoreRequest

def test():
    print("Loading models...")
    load_model()
    
    print("Testing safe merchant request...")
    req_safe = ScoreRequest(
        merchant_age_days=1000, 
        total_transactions=1500, 
        total_volume_usd=50000, 
        unique_countries=5, 
        chargeback_rate=0.01
    )
    res_safe = score_merchant(req_safe)
    print(f"Safe Merchant Result: {res_safe}")

    print("Testing anomalous merchant request...")
    req_anom = ScoreRequest(
        merchant_age_days=10, 
        total_transactions=50000, 
        total_volume_usd=5000000, 
        unique_countries=25, 
        chargeback_rate=0.08
    )
    res_anom = score_merchant(req_anom)
    print(f"Anomalous Merchant Result: {res_anom}")

if __name__ == "__main__":
    test()
