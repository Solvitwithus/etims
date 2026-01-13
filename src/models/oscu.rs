use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct SalesTransactionPayload {
    pub pin: String,
    pub branch_code: String,
    pub sale_date: String,
    pub payment_type_code: String,
    pub total_amount: f64,
}

#[derive(Serialize)]
pub struct SalesInvoicePayload {
    pub invoice_no: String,
    pub total_amount: f64,
}

#[derive(Debug, Deserialize)]
pub struct OscuInvoiceResponse {
    pub receipt_number: String,
    pub receipt_date: String,
    pub internal_data: String,
    pub signature: String,
}
