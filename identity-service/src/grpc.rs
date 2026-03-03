use tonic::{Request, Response, Status};
use std::sync::Arc;
use uuid::Uuid;
use crate::services::identity_service::IdentityService;

// Include the generated proto definitions
pub mod identity_proto {
    tonic::include_proto!("identity");
}

use identity_proto::identity_service_server::IdentityService as GrpcIdentityServiceTrait;
use identity_proto::{IdentityRequest, IdentityResponse};

pub struct GrpcIdentityService {
    pub identity_service: Arc<IdentityService>,
}

#[tonic::async_trait]
impl GrpcIdentityServiceTrait for GrpcIdentityService {
    async fn get_merchant_identity(
        &self,
        request: Request<IdentityRequest>,
    ) -> Result<Response<IdentityResponse>, Status> {
        let req = request.into_inner();
        
        let merchant_id = Uuid::parse_str(&req.merchant_id)
            .map_err(|_| Status::invalid_argument("Invalid Merchant UUID"))?;

        // Fetch from database
        let merchant = self.identity_service.get_merchant(merchant_id)
            .await
            .map_err(|_| Status::internal("Database error"))?;

        match merchant {
            Some(m) => {
                // Calculate age in days
                let now = chrono::Utc::now().naive_utc();
                let duration = now.signed_duration_since(m.created_at);
                let age_days = duration.num_days() as i32;

                let reply = IdentityResponse {
                    id: m.id.to_string(),
                    name: m.legal_name,
                    rmk_version: m.key_version.to_string(),
                    status: m.status,
                    age_days,
                };
                Ok(Response::new(reply))
            }
            None => Err(Status::not_found("Merchant not found")),
        }
    }
}
