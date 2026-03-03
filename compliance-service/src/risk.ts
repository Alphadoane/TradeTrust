import axios from 'axios';

const RISK_ENGINE_URL = process.env.RISK_ENGINE_URL || 'http://localhost:8000';

export interface RiskScoreResponse {
    risk_score: number;
    risk_level: string;
    flags: string[];
}

export async function submitToRiskEngine(features: any): Promise<RiskScoreResponse> {
    try {
        const response = await axios.post(`${RISK_ENGINE_URL}/score`, {
            merchant_age_days: features.age_days,
            total_transactions: features.total_transactions,
            total_volume_usd: features.total_volume_usd,
            unique_countries: features.unique_countries,
            chargeback_rate: features.chargeback_rate
        });
        return response.data;
    } catch (error) {
        console.error("Failed to reach Risk Engine:", error);
        throw new Error("Unable to evaluate AI Risk Score.");
    }
}
