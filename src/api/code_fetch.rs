use serde::Deserialize;
use std::time::Duration;

const SERVER_URL: &str = "https://algocode.com.cn/api/v1/code/";

static CLIENT: std::sync::LazyLock<reqwest::blocking::Client> = std::sync::LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("Failed to create HTTP client")
});

#[derive(Clone, Debug, Deserialize)]
pub struct StudentCode {
    pub code: String,
    #[serde(default)]
    pub file_name: Option<String>,
    pub timestamp: i64,
}

pub fn fetch_code(device_id: &str) -> Option<StudentCode> {
    let url = format!("{}{}", SERVER_URL, device_id);
    match CLIENT.get(&url).send() {
        Ok(resp) if resp.status().is_success() => resp.json::<StudentCode>().ok(),
        _ => None,
    }
}
