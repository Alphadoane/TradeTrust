const express = require('express');
const cors = require('cors');
const { createProxyMiddleware } = require('http-proxy-middleware');
const axios = require('axios');
const NodeCache = require('node-cache');

const app = express();
const PORT = process.env.PORT || 5000;

// Initialize cache with a 10 second standard TTL (time-to-live)
const dossierCache = new NodeCache({ stdTTL: 10 });

app.use(cors());
// Temporarily enable express.json to parse UI Kill Switch responses
app.use(express.json());
// Note: We don't use express.json() globally in most files here because it can interfere 
// with http-proxy-middleware when forwarding POST bodies.

// Health check endpoint
app.get('/health', (req, res) => {
    res.json({ status: 'ok', service: 'api-gateway', layer: 4 });
});

// Proxy route for Identity Service (Rust backend on 3000)
app.use('/api/identity', createProxyMiddleware({
    target: 'http://localhost:3000',
    changeOrigin: true,
    pathRewrite: { '^/api/identity': '' },
}));

// Proxy route for Compliance Service (Node backend on 4000)
app.use('/api/compliance', createProxyMiddleware({
    target: 'http://localhost:4000',
    changeOrigin: true,
    pathRewrite: { '^/api/compliance': '' },
}));

// Route UI Dash traffic for active incidents straight to Compliance API
app.use('/api/incidents', createProxyMiddleware({
    target: 'http://localhost:4000/reports/incidents',
    changeOrigin: true,
    pathRewrite: { '^/api/incidents': '' }
}));

// Proxy route for Risk Engine (FastAPI backend on 8000)
app.use('/api/risk', createProxyMiddleware({
    target: 'http://localhost:8000',
    changeOrigin: true,
    pathRewrite: { '^/api/risk': '' },
}));

// Unified Dossier Endpoint
// Automatically aggregates data across the services behind the scenes
app.get('/api/v1/dossier/:id', async (req, res) => {
    try {
        const merchantId = req.params.id;

        // 1. Check Cache
        const cachedDossier = dossierCache.get(merchantId);
        if (cachedDossier) {
            console.log(`[CACHE HIT] Delivering fast dossier for ${merchantId}`);
            return res.json({
                status: "success",
                cached: true,
                data: cachedDossier
            });
        }

        // 2. Cache Miss: Fetch from Compliance service
        console.log(`[CACHE MISS] Fetching fresh dossier for ${merchantId}`);
        const complianceResponse = await axios.get(`http://localhost:4000/reports/merchant/${merchantId}`);
        const dossier = complianceResponse.data;

        // --- ASYNCHRONOUS SECURITY ESCALATION ---
        if (dossier?.risk?.risk_level === 'CRITICAL' || dossier?.risk?.risk_level === 'HIGH') {
            const riskData = {
                riskLevel: dossier.risk.risk_level,
                aiScore: dossier.risk
            };

            // Fire-and-forget webhook to Compliance Service
            console.log(`[GATEWAY-INTERCEPTOR] High risk detected for ${merchantId}. Firing escalation webhook.`);
            axios.post(`http://localhost:4000/reports/escalate/${merchantId}`, riskData)
                .catch(err => console.error(`[Webhook Failed] Could not escalate incident for ${merchantId}: ${err.message}`));
        }

        // 3. Save to Cache
        dossierCache.set(merchantId, dossier);

        res.json({
            status: "success",
            cached: false,
            data: dossier
        });

    } catch (error) {
        console.error("Error creating unified dossier:", error.message);
        if (error.response && error.response.status === 404) {
            return res.status(404).json({ error: 'Merchant not found or no data available.' });
        }
        res.status(500).json({ error: 'Internal server error while fetching unified dossier.' });
    }
});

app.listen(PORT, () => {
    console.log(`Interoperability API Gateway running on port ${PORT}`);
});
