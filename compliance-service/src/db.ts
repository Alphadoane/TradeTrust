import { Pool } from 'pg';
import * as grpc from '@grpc/grpc-js';
import * as protoLoader from '@grpc/proto-loader';
import path from 'path';
import dotenv from 'dotenv';
dotenv.config();

const pool = new Pool({
    connectionString: process.env.DATABASE_URL || 'postgresql://postgres:Doane40640666@localhost:5432/tradetrust',
});

const PROTO_PATH = path.join(__dirname, '../../proto/identity.proto');
const packageDefinition = protoLoader.loadSync(PROTO_PATH, {
    keepCase: true,
    longs: String,
    enums: String,
    defaults: true,
    oneofs: true
});
const protoDescriptor = grpc.loadPackageDefinition(packageDefinition);
const identitySvc: any = protoDescriptor.identity;

// Connect to the Rust gRPC server
const identityClient = new identitySvc.IdentityService('127.0.0.1:50051', grpc.credentials.createInsecure());

/**
 * Fetches merchant details via high-speed gRPC, and aggregates activity stats.
 */
export async function getMerchantComplianceData(merchantId: string) {
    // 1. Fetch Core Identity over gRPC Mesh instead of Postgres or HTTP REST
    const merchant: any = await new Promise((resolve, reject) => {
        identityClient.GetMerchantIdentity({ merchant_id: merchantId }, (err: any, response: any) => {
            if (err) {
                if (err.code === grpc.status.NOT_FOUND) {
                    resolve(null);
                } else {
                    reject(err);
                }
            } else {
                resolve(response);
            }
        });
    });

    if (!merchant) {
        return null;
    }

    // Predict volume based on age to serve as inputs for the AI scoring
    const ageInDays = merchant.age_days || 1;
    const txCount = ageInDays * 15;
    const totalVol = txCount * 120; // Avg $120 a transaction
    const countries = 5; // Synthetic proxy for this demo

    // Count Credentials and Revocations
    const credsResult = await pool.query(
        `SELECT COUNT(*) as total_creds, 
            SUM(CASE WHEN revoked = true THEN 1 ELSE 0 END) as revoked_creds 
     FROM credentials WHERE merchant_id = $1`,
        [merchantId]
    );

    const stats = credsResult.rows[0];
    const totalCreds = parseInt(stats.total_creds) || 0;
    const revokedCreds = parseInt(stats.revoked_creds) || 0;
    let chargebackRate = 0.01; // Base rate
    if (totalCreds > 0) {
        // If they have revoked credentials, increase their chargeback/anomaly rate proxy
        chargebackRate = revokedCreds / totalCreds;
    }

    return {
        merchant: {
            id: merchant.id,
            name: merchant.name,
            rmk_version: merchant.rmk_version,
            status: merchant.status,
            age_days: ageInDays
        },
        activity: {
            total_transactions: txCount,
            total_volume_usd: totalVol,
            unique_countries: countries,
            chargeback_rate: chargebackRate,
            active_credentials: totalCreds - revokedCreds,
            revoked_credentials: revokedCreds
        }
    };
}

/**
 * Escalate an incident to the Threat Database for human review.
 */
export async function escalateIncident(merchantId: string, riskLevel: string, aiScore: any) {
    const query = `
        INSERT INTO incidents (merchant_id, risk_level, ai_score) 
        VALUES ($1, $2, $3) 
        RETURNING *;
    `;
    const values = [merchantId, riskLevel, JSON.stringify(aiScore)];
    const result = await pool.query(query, values);
    return result.rows[0];
}

/**
 * Fetches all incidents currently requiring human review.
 */
export async function getActiveIncidents() {
    const query = `
        SELECT * FROM incidents 
        WHERE status = 'PENDING_REVIEW' 
        ORDER BY created_at DESC;
    `;
    const result = await pool.query(query);
    return result.rows;
}

/**
 * Updates the incident status after human intervention.
 */
export async function resolveIncident(incidentId: string, status: string) {
    const query = `
        UPDATE incidents 
        SET status = $2 
        WHERE id = $1 
        RETURNING *;
    `;
    const result = await pool.query(query, [incidentId, status]);
    return result.rows[0];
}
