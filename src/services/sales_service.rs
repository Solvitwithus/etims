use crate::{
    config::OscuConfig,
    models::{oscu::*, sale::*},
    services::oscu_client,
};
use chrono::Utc;
use uuid::Uuid;

pub async fn process_sale(req: SaleRequest) -> Result<OscuInvoiceResponse, String> {
    let total_amount: f64 = req
        .items
        .iter()
        .map(|i| i.unit_price * i.quantity as f64)
        .sum();

    let invoice_no = format!("INV-{}", Uuid::new_v4());

    // 1️⃣ Send sales transaction
    let transaction = SalesTransactionPayload {
        pin: OscuConfig::pin().to_string(),
        branch_code: OscuConfig::branch_code().to_string(),
        sale_date: Utc::now().to_rfc3339(),
        payment_type_code: req.payment_type,
        total_amount,
    };

    oscu_client::send_sales_transaction(transaction).await?;

    // 2️⃣ Send sales invoice
    let invoice = SalesInvoicePayload {
        invoice_no,
        total_amount,
    };

    let response = oscu_client::send_sales_invoice(invoice).await?;

    Ok(response)
}
