use serde::Serialize;

#[derive(Serialize)]
pub struct ReceiptResponse {
    pub status: String,
    pub receipt_number: String,
    pub signature: String,
}
