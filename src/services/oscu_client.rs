use crate::{config::OscuConfig, models::oscu::*};
use reqwest::Client;

pub async fn send_sales_transaction(
    payload: SalesTransactionPayload,
) -> Result<(), String> {
    let client = Client::new();

    client
        .post(format!("{}/sales/transaction", OscuConfig::base_url()))
        .json(&payload)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn send_sales_invoice(
    payload: SalesInvoicePayload,
) -> Result<OscuInvoiceResponse, String> {
    let client = Client::new();

    let res = client
        .post(format!("{}/sales/invoice", OscuConfig::base_url()))
        .json(&payload)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<OscuInvoiceResponse>()
        .await
        .map_err(|e| e.to_string())?;

    Ok(res)
}
