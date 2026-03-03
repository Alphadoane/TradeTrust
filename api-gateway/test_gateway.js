const axios = require('axios');

async function testGateway() {
    console.log("Testing API Gateway Health...");
    try {
        const health = await axios.get('http://localhost:5000/health');
        console.log("Health Check:", health.data);
    } catch (e) {
        console.error("Health Check Failed:", e.message);
    }

    console.log("\nTesting /api/v1/dossier/1...");
    try {
        const result = await axios.get('http://localhost:5000/api/v1/dossier/1');
        console.log("Dossier Result:");
        console.log(JSON.stringify(result.data, null, 2));
    } catch (e) {
        if (e.response && e.response.status === 404) {
            console.log("Dossier returned 404 (Expected if backend has no data or is not running).");
        } else {
            console.error("Dossier Check Failed:", e.message);
        }
    }
}

testGateway();
