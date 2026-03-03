import PDFDocument from 'pdfkit';

export async function generateCompliancePDF(data: any): Promise<Buffer> {
    return new Promise((resolve, reject) => {
        try {
            const doc = new PDFDocument({ margin: 50 });
            let buffers: Buffer[] = [];

            doc.on('data', buffers.push.bind(buffers));
            doc.on('end', () => {
                const pdfData = Buffer.concat(buffers);
                resolve(pdfData);
            });

            // Header
            doc.fontSize(20).text('TradeTrust Compliance Dossier', { align: 'center' });
            doc.moveDown();
            doc.fontSize(10).text(`Generated: ${new Date().toISOString()}`, { align: 'right' });
            doc.moveDown(2);

            // Entity Details
            doc.fontSize(14).text('Entity Details', { underline: true });
            doc.fontSize(10)
                .text(`Merchant ID: ${data.merchant.id}`)
                .text(`Legal Name: ${data.merchant.legal_name}`)
                .text(`Jurisdiction (Country Code): ${data.merchant.country_code}`)
                .text(`Platform Age: ${data.merchant.age_days} days`)
                .text(`Status: ${data.merchant.status}`);
            doc.moveDown(2);

            // Verifiable Credentials
            doc.fontSize(14).text('Credential Activity', { underline: true });
            doc.fontSize(10)
                .text(`Active Credentials: ${data.activity.active_credentials}`)
                .text(`Revoked Credentials: ${data.activity.revoked_credentials}`)
                .text(`Estimated Transaction Volume: $${data.activity.total_volume_usd.toLocaleString()}`);
            doc.moveDown(2);

            // AI Risk Engine Report
            doc.fontSize(14).text('AI Risk Assessment', { underline: true });

            // Color code risk
            let riskColor = 'black';
            if (data.risk.risk_level === 'LOW') riskColor = 'green';
            else if (data.risk.risk_level === 'MEDIUM') riskColor = '#b8860b'; // Dark Goldenrod
            else if (data.risk.risk_level === 'HIGH') riskColor = 'orange';
            else riskColor = 'red';

            doc.fontSize(12).fillColor(riskColor)
                .text(`Risk Score: ${data.risk.risk_score} / 100`)
                .text(`Risk Level: ${data.risk.risk_level}`);

            doc.fillColor('black').moveDown();

            if (data.risk.flags && data.risk.flags.length > 0) {
                doc.fontSize(12).text('Risk Flags:');
                data.risk.flags.forEach((flag: string) => {
                    doc.fontSize(10).text(`• ${flag}`, { indent: 20 });
                });
            } else {
                doc.fontSize(10).text('No flags detected. Profile is consistent with safe behavior.');
            }

            // Footer
            doc.fontSize(8).fillColor('gray').text('CONFIDENTIAL. Property of the TradeTrust Network.', { align: 'center' });

            doc.end();
        } catch (error) {
            reject(error);
        }
    });
}
