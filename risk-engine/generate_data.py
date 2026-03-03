import pandas as pd
import numpy as np
import os

def generate_synthetic_data(num_samples: int = 5000) -> pd.DataFrame:
    """Generates synthetic merchant transaction and profile data."""
    np.random.seed(42)

    data = []
    for _ in range(num_samples):
        # Base features
        merchant_age_days = np.random.randint(1, 3650)
        total_transactions = np.abs(np.random.normal(1000, 500))
        total_volume_usd = np.abs(np.random.normal(50000, 20000))
        unique_countries = np.random.randint(1, 10)
        chargeback_rate = np.clip(np.random.normal(0.005, 0.002), 0, 1)

        # Introduce anomalies (~5% of the data)
        is_anomalous = np.random.rand() < 0.05
        if is_anomalous:
            # Anomalies: Brand new merchants doing massive global volume with high chargebacks
            merchant_age_days = np.random.randint(1, 30)
            total_transactions = np.abs(np.random.normal(50000, 10000))
            total_volume_usd = np.abs(np.random.normal(5000000, 1000000))
            unique_countries = np.random.randint(15, 50)
            chargeback_rate = np.clip(np.random.normal(0.08, 0.02), 0, 1)

        data.append({
            "merchant_age_days": merchant_age_days,
            "total_transactions": total_transactions,
            "total_volume_usd": total_volume_usd,
            "unique_countries": unique_countries,
            "chargeback_rate": chargeback_rate,
            "is_anomalous_label": int(is_anomalous) # 1 if anomalous, 0 if normal
        })

    df = pd.DataFrame(data)
    
    # Save the dataset
    os.makedirs("data", exist_ok=True)
    df.to_csv("data/synthetic_merchants.csv", index=False)
    print(f"Generated {num_samples} synthetic merchant records.")
    return df

if __name__ == "__main__":
    generate_synthetic_data()
