use tokio::time::{sleep, Duration};
use tracing::{error, info};

mod config; mod http; mod core;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    config::init_env_and_logging();
    info!("listing-rust-bot booted");
    loop {
        if let Err(e) = core::health_check_binance().await { error!("health_check error: {e}"); }
        sleep(Duration::from_secs(3)).await;
    }
}
