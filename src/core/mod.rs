use crate::http::http_client;
use tracing::info;

const BINANCE: &str = "https://api.binance.com";

pub async fn health_check_binance() -> anyhow::Result<()> {
    let cli = http_client();
    let ping = cli.get(format!("{}/api/v3/ping", BINANCE)).send().await?;
    anyhow::ensure!(ping.status().is_success(), "ping failed: {}", ping.status());
    let time = cli.get(format!("{}/api/v3/time", BINANCE)).send().await?.text().await?;
    info!("binance ping ok; server time: {}", time);
    Ok(())
}
