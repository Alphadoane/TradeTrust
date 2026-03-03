const { Pool } = require('pg');

const pool = new Pool({
    connectionString: 'postgres://postgres:Doane40640666@localhost:5432/tradetrust'
});

async function run() {
    try {
        await pool.query(`
      CREATE TABLE IF NOT EXISTS incidents (
        id SERIAL PRIMARY KEY,
        merchant_id UUID NOT NULL,
        risk_level VARCHAR(50) NOT NULL,
        ai_score JSONB NOT NULL,
        status VARCHAR(50) DEFAULT 'PENDING_REVIEW',
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
      );
    `);
        console.log("Table created");
        process.exit(0);
    } catch (e) {
        console.error(e);
        process.exit(1);
    }
}
run();
