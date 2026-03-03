use axum::{
    routing::{get, post},
    Router,
    Json,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use dotenvy::dotenv;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod crypto;
mod db;
mod error;
mod models;
mod services;
mod grpc;

use std::env;

use crypto::keys::MasterKey;
use services::{identity_service::IdentityService, credential_service::CredentialService};

// Basic health check endpoint
async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "service": "identity-service" }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "identity_service=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = db::establish_connection_pool(&db_url).await?;

    // In a real system, RMK is loaded from secure environment variables or HSM.
    // We deterministically generate one for demo purposes, or load from ENV.
    // Demo RMK logic:
    let rmk_secret_phrase = env::var("RMK_SECRET").unwrap_or_else(|_| "demo-rmk-not-for-production-use-!!".to_string());
    let mut key_bytes = [0u8; 32];
    let copy_len = std::cmp::min(rmk_secret_phrase.as_bytes().len(), 32);
    key_bytes[..copy_len].copy_from_slice(&rmk_secret_phrase.as_bytes()[..copy_len]);

    let master_key = MasterKey { version: 1, key: key_bytes };

    // Seed the Master Key in the database to satisfy foreign key constraints
    sqlx::query!(
        r#"
        INSERT INTO master_keys (rmk, version, created_at, status)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (version) DO NOTHING
        "#,
        &master_key.key[..],
        master_key.version,
        chrono::Utc::now().naive_utc(),
        "ACTIVE"
    )
    .execute(&pool)
    .await?;

    // Initialize Services
    let identity_service = Arc::new(IdentityService::new(pool.clone(), master_key));
    let credential_service = Arc::new(CredentialService::new(pool.clone(), identity_service.clone()));

    // Run gRPC server in a separate task
    let grpc_addr = "0.0.0.0:50051".parse().unwrap();
    let grpc_identity_service = grpc::GrpcIdentityService {
        identity_service: identity_service.clone(),
    };
    
    // Using Server from tonic to construct the gRPC server
    let grpc_service = grpc::identity_proto::identity_service_server::IdentityServiceServer::new(grpc_identity_service);
    
    tracing::debug!("gRPC Server listening on {}", grpc_addr);
    tokio::spawn(async move {
        tonic::transport::Server::builder()
            .add_service(grpc_service)
            .serve(grpc_addr)
            .await
            .expect("Failed to start gRPC server");
    });

    // Build Router
    let app = Router::new()
        .route("/health", get(health_check))
        // Merchants API
        .route("/merchants", post(api::merchants::create_merchant))
        .with_state(identity_service.clone())
        .route("/merchants/:id/rotate-key", post(api::merchants::rotate_key))
        .with_state(identity_service.clone())
        .route("/merchants/:id/revoke", post(api::merchants::revoke_key))
        .with_state(identity_service.clone())
        // Credentials API
        .route("/credentials", post(api::credentials::issue_credential))
        .with_state(credential_service.clone())
        .route("/credentials/:id/revoke", post(api::credentials::revoke_credential))
        .with_state(credential_service.clone())
        // Verification API
        .route("/verify", post(api::verify::verify_credential))
        .with_state(credential_service.clone());


    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    tracing::debug!("Axum HTTP listening on {}", addr);
    
    let listener = TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
