use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SaleRequest {
    pub customer_pin: Option<String>,
    pub items: Vec<SaleItem>,
    pub payment_type: String,
}

#[derive(Debug, Deserialize)]
pub struct SaleItem {
    pub item_code: String,
    pub quantity: u32,
    pub unit_price: f64,
}

#[derive(Debug, Serialize)]
pub struct Sale {
    pub invoice_no: String,
    pub total_amount: f64,
}
