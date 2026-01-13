pub struct OscuConfig;

impl OscuConfig {
    pub fn base_url() -> &'static str {
        "https://etims-api-sbx.kra.go.ke/etims-api"
    }

    pub fn pin() -> &'static str {
        "A123456789B"
    }

    pub fn branch_code() -> &'static str {
        "001"
    }

    pub fn device_serial() -> &'static str {
        "DEVICE-SBX-001"
    }
}
