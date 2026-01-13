use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct OscuConfig {
    pub base_url: String,
    pub pin: String,
    pub branch_code: String,
    pub device_serial: String,
}

impl OscuConfig {
    pub fn from_env() -> Self {
        dotenv().ok();

        Self {
            base_url: env::var("OSCU_BASE_URL")
                .expect("OSCU_BASE_URL not set"),
            pin: env::var("OSCU_PIN")
                .expect("OSCU_PIN not set"),
            branch_code: env::var("OSCU_BRANCH_CODE")
                .expect("OSCU_BRANCH_CODE not set"),
            device_serial: env::var("OSCU_DEVICE_SERIAL")
                .expect("OSCU_DEVICE_SERIAL not set"),
        }
    }
}
