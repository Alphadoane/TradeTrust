import { useState, useEffect } from 'react';
import axios from 'axios';
import { Activity, Shield, AlertTriangle, CheckCircle, Database, Server, Server as ServerIcon } from 'react-feather';

// Types
type ServiceHealth = 'online' | 'offline' | 'checking';

interface Incident {
  id: number;
  merchant_id: string;
  risk_level: 'HIGH' | 'CRITICAL';
  ai_score: {
    risk_level: string;
    risk_score: number;
    rl_action?: string;
  };
  status: 'PENDING_REVIEW' | 'CLEARED' | 'REVOKED';
  created_at: string;
}

const API_BASE = 'http://localhost:5000/api';

function App() {
  const [health, setHealth] = useState<Record<string, ServiceHealth>>({
    gateway: 'checking',
    risk: 'checking',
    identity: 'checking',
    compliance: 'checking'
  });

  const [incidents, setIncidents] = useState<Incident[]>([]);
  const [selectedIncident, setSelectedIncident] = useState<Incident | null>(null);

  // Poll Health
  useEffect(() => {
    const checkHealth = async () => {
      try {
        await axios.get('http://localhost:5000/health');
        setHealth(prev => ({ ...prev, gateway: 'online' }));
      } catch { setHealth(prev => ({ ...prev, gateway: 'offline' })); }

      try {
        await axios.get(`${API_BASE}/risk/health`);
        setHealth(prev => ({ ...prev, risk: 'online' }));
      } catch { setHealth(prev => ({ ...prev, risk: 'offline' })); }

      try {
        await axios.get(`${API_BASE}/identity/health`);
        setHealth(prev => ({ ...prev, identity: 'online' }));
      } catch { setHealth(prev => ({ ...prev, identity: 'offline' })); }

      try {
        await axios.get(`${API_BASE}/compliance/health`);
        setHealth(prev => ({ ...prev, compliance: 'online' }));
      } catch { setHealth(prev => ({ ...prev, compliance: 'offline' })); }
    };

    checkHealth();
    const interval = setInterval(checkHealth, 5000);
    return () => clearInterval(interval);
  }, []);

  // Fetch Incidents
  useEffect(() => {
    const fetchIncidents = async () => {
      try {
        const res = await axios.get(`${API_BASE}/incidents/active`);
        if (Array.isArray(res.data)) {
          setIncidents(res.data);
          // Auto-select first if none selected
          if (res.data.length > 0 && !selectedIncident) {
            setSelectedIncident(res.data[0]);
          }
        }
      } catch (err) {
        console.error('Failed to fetch incidents', err);
      }
    };

    fetchIncidents();
    const interval = setInterval(fetchIncidents, 3000);
    return () => clearInterval(interval);
  }, [selectedIncident]);

  const handleResolve = async (id: number, status: 'CLEARED' | 'REVOKED') => {
    try {
      await axios.post(`${API_BASE}/incidents/${id}/resolve`, { status });
      // Remove from UI instantly
      setIncidents(incidents.filter(i => i.id !== id));
      setSelectedIncident(null);
    } catch (err) {
      console.error('Resolution failed', err);
      alert('Failed to resolve incident. Check console.');
    }
  };

  return (
    <div className="app-container">
      {/* Top Bar */}
      <header className="topbar">
        <div className="brand">
          <Shield className="brand-icon" size={28} />
          <span>TradeTrust SOC Radar</span>
        </div>
        <div style={{ display: 'flex', gap: '1rem', alignItems: 'center' }}>
          <Activity size={18} color="var(--status-good)" />
          <span style={{ fontSize: '0.9rem', color: 'var(--text-secondary)' }}>System Active</span>
        </div>
      </header>

      {/* Main Content */}
      <main className="main-content">

        {/* Left Sidebar: Radar & Mesh */}
        <aside className="system-mesh">
          <div className="panel">
            <div className="panel-title">
              <Database size={16} /> Grid Health
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
              <div className="mesh-node">
                <div className="node-info">
                  <ServerIcon size={16} color="var(--accent-cyan)" /> API Gateway
                </div>
                <div className={`status-dot ${health.gateway}`} />
              </div>
              <div className="mesh-node">
                <div className="node-info">
                  <Activity size={16} color="#f472b6" /> AI Risk Engine
                </div>
                <div className={`status-dot ${health.risk}`} />
              </div>
              <div className="mesh-node">
                <div className="node-info">
                  <Shield size={16} color="#fbbf24" /> Rust Identity Core
                </div>
                <div className={`status-dot ${health.identity}`} />
              </div>
              <div className="mesh-node">
                <div className="node-info">
                  <Database size={16} color="#818cf8" /> Compliance DB
                </div>
                <div className={`status-dot ${health.compliance}`} />
              </div>
            </div>
          </div>
        </aside>

        {/* Right Area: Incident Feed */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: '2rem' }}>
          <div className="panel">
            <div className="panel-title" style={{ color: 'var(--status-critical)' }}>
              <AlertTriangle size={18} /> Threat Quarantine (Found {incidents.length})
            </div>

            {incidents.length === 0 ? (
              <div style={{ textAlign: 'center', padding: '3rem', color: 'var(--text-secondary)' }}>
                <CheckCircle size={48} style={{ opacity: 0.2, marginBottom: '1rem' }} />
                <p>No active threats detected. The grid is secure.</p>
              </div>
            ) : (
              <div className="incidents-container">
                {incidents.map(incident => (
                  <div
                    key={incident.id}
                    className={`incident-card risk-${incident.risk_level}`}
                    onClick={() => setSelectedIncident(incident)}
                    style={{
                      backgroundColor: selectedIncident?.id === incident.id ? 'rgba(255,255,255,0.05)' : '',
                      borderColor: selectedIncident?.id === incident.id ? 'var(--accent-cyan)' : ''
                    }}
                  >
                    <div className="incident-details">
                      <h3>Threat Detected: Merchant {incident.merchant_id.split('-')[0]}...</h3>
                      <div className="incident-meta">
                        <span className={`badge ${incident.risk_level}`}>{incident.risk_level} PROBABILITY</span>
                        <span>Score: {incident.ai_score?.risk_score?.toFixed(2) || 'N/A'}</span>
                        <span>{new Date(incident.created_at).toLocaleTimeString()}</span>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Kill Switch Detail Action */}
          {selectedIncident && (
            <div className="panel" style={{ borderLeft: '4px solid var(--status-critical)' }}>
              <div className="panel-title">
                Human-In-The-Loop Resolution
              </div>
              <div className="ai-telemetry">
                <p>{'>'} MERCHANT_ID: {selectedIncident.merchant_id}</p>
                <p>{'>'} AI_RISK_SCORE: {selectedIncident.ai_score?.risk_score}</p>
                <p>{'>'} ISOLATION_FOREST_LEVEL: {selectedIncident.risk_level}</p>
                <p>{'>'} AGENT_PREDICTION: {selectedIncident.ai_score?.rl_action || 'N/A'}</p>
                <p style={{ marginTop: '1rem', color: 'var(--status-high-risk)' }}>
                  [!] Anomaly detected in transaction behavior. Action required.
                </p>
              </div>

              <div className="resolution-panel">
                <div className="actions">
                  <button className="btn-dismiss" onClick={() => handleResolve(selectedIncident.id, 'CLEARED')}>
                    Mark False Positive
                  </button>
                  <button className="btn-revoke" onClick={() => handleResolve(selectedIncident.id, 'REVOKED')}>
                    <AlertTriangle size={16} /> Confirm & Revoke Key
                  </button>
                </div>
              </div>
            </div>
          )}

        </div>
      </main>
    </div>
  );
}

export default App;
