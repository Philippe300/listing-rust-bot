use reqwest::Client;
use std::time::Duration;

pub fn http_client() -> Client {
    Client::builder()
        .user_agent("listing-rust-bot/0.1")
        .timeout(Duration::from_secs(10))
        .use_rustls_tls()
        .build()
        .expect("http client build")
}
