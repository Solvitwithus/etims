use axum::{Json, http::StatusCode};
use crate::{
    models::{sale::SaleRequest, receipt::ReceiptResponse},
    services::sales_service,
};

pub async fn create_sale(
    Json(payload): Json<SaleRequest>,
) -> Result<Json<ReceiptResponse>, StatusCode> {
    match sales_service::process_sale(payload).await {
        Ok(oscu_res) => Ok(Json(ReceiptResponse {
            status: "APPROVED".into(),
            receipt_number: oscu_res.receipt_number,
            signature: oscu_res.signature,
        })),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}
