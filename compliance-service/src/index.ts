import express from 'express';
import { getMerchantComplianceData, escalateIncident, getActiveIncidents, resolveIncident } from './db';
import { submitToRiskEngine } from './risk';
import { generateCompliancePDF } from './pdf';

const app = express();
const PORT = process.env.PORT || 4000;

app.use(express.json());

app.get('/health', (req, res) => {
    res.json({ status: 'ok', service: 'compliance-service' });
});

app.get('/reports/merchant/:id', async (req, res) => {
    try {
        const { id } = req.params;

        // 1. Ingest core PKI & DB data
        const merchantData = await getMerchantComplianceData(id);
        if (!merchantData) {
            return res.status(404).json({ error: 'Merchant not found or no data available.' });
        }

        // 2. Fetch AI Risk Score
        const riskReport = await submitToRiskEngine({
            age_days: merchantData.merchant.age_days,
            total_transactions: merchantData.activity.total_transactions,
            total_volume_usd: merchantData.activity.total_volume_usd,
            unique_countries: merchantData.activity.unique_countries,
            chargeback_rate: merchantData.activity.chargeback_rate
        });

        // 3. Aggregate JSON Dossier
        const dossier = {
            ...merchantData,
            risk: riskReport
        };

        res.json(dossier);

    } catch (error: any) {
        console.error(error);
        res.status(500).json({ error: 'Internal server error while building compliance report.' });
    }
});

app.get('/reports/merchant/:id/pdf', async (req, res) => {
    try {
        const { id } = req.params;

        // 1. Ingest core PKI & DB data
        const merchantData = await getMerchantComplianceData(id);
        if (!merchantData) {
            return res.status(404).json({ error: 'Merchant not found or no data available.' });
        }

        // 2. Fetch AI Risk Score
        const riskReport = await submitToRiskEngine({
            age_days: merchantData.merchant.age_days,
            total_transactions: merchantData.activity.total_transactions,
            total_volume_usd: merchantData.activity.total_volume_usd,
            unique_countries: merchantData.activity.unique_countries,
            chargeback_rate: merchantData.activity.chargeback_rate
        });

        // 3. Aggregate 
        const dossier = {
            ...merchantData,
            risk: riskReport
        };

        // 4. Generate PDF Document
        const pdfBuffer = await generateCompliancePDF(dossier);

        res.set({
            'Content-Type': 'application/pdf',
            'Content-Disposition': `attachment; filename="TradeTrust_Compliance_${id}.pdf"`,
            'Content-Length': pdfBuffer.length,
        });

        res.send(pdfBuffer);

    } catch (error: any) {
        console.error(error);
        res.status(500).json({ error: 'Internal server error while building PDF report.' });
    }
});

app.post('/reports/escalate/:id', async (req, res) => {
    try {
        const { id } = req.params;
        const { riskLevel, aiScore } = req.body;

        if (!riskLevel || !aiScore) {
            return res.status(400).json({ error: 'Missing riskLevel or aiScore in payload.' });
        }

        const incident = await escalateIncident(id, riskLevel, aiScore);

        console.log(`[ESCALATION] Merchant ${id} flagged with ${riskLevel} risk. Threat logged to DB.`);

        res.json({
            status: 'success',
            message: 'Incident escalated and quarantined for review.',
            incident_id: incident.id
        });

    } catch (error: any) {
        console.error('Error escalating incident:', error);
        res.status(500).json({ error: 'Failed to escalate incident.' });
    }
});

app.get('/reports/incidents/active', async (req, res) => {
    try {
        const incidents = await getActiveIncidents();
        res.json(incidents);
    } catch (error: any) {
        console.error('Error fetching active incidents:', error);
        res.status(500).json({ error: 'Failed to fetch active incidents.' });
    }
});

app.post('/reports/incidents/:id/resolve', async (req, res) => {
    try {
        const { id } = req.params;
        const { status } = req.body; // Expects 'CLEARED' or 'REVOKED'

        if (!status || !['CLEARED', 'REVOKED'].includes(status)) {
            return res.status(400).json({ error: 'Invalid status. Must be CLEARED or REVOKED.' });
        }

        const incident = await resolveIncident(id, status);

        console.log(`[RESOLUTION] Incident ${id} resolved with status: ${status}`);

        res.json({
            status: 'success',
            message: `Incident resolved successfully.`,
            incident
        });
    } catch (error: any) {
        console.error('Error resolving incident:', error);
        res.status(500).json({ error: 'Failed to resolve incident.' });
    }
});

app.listen(PORT, () => {
    console.log(`Compliance Service listening on port ${PORT}`);
});
