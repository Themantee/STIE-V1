mod config;
mod rpc;
mod ingestion;
mod decoder;
mod analysis;
mod output;
mod types;

use anyhow::Result;
use env_logger::Env;
use config::Config;
use rpc::RpcLayer;
use ingestion::SlotIngestor;
use output::ConsoleOutput;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let config = Config::load();
    let rpc = RpcLayer::new(&config.rpc_url)?;
    let output = ConsoleOutput::new();

    let mut ingestor = SlotIngestor::new(rpc, output);
    ingestor.run().await?;

    Ok(())
}
