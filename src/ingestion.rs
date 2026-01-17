use anyhow::Result;
use log::{info, warn};
use tokio::time::{sleep, Duration};

use crate::rpc::RpcLayer;
use crate::decoder::decode_block;
use crate::analysis::analyze_transaction;
use crate::output::OutputSink;

pub struct SlotIngestor<O: OutputSink> {
    rpc: RpcLayer,
    output: O,
    last_slot: u64,
}

impl<O: OutputSink> SlotIngestor<O> {
    pub fn new(rpc: RpcLayer, output: O) -> Self {
        Self {
            rpc,
            output,
            last_slot: 0,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        loop {
            let current_slot = self.rpc.get_latest_slot().await?;

            if self.last_slot == 0 {
                self.last_slot = current_slot;
            }

            while self.last_slot <= current_slot {
                match self.rpc.get_block(self.last_slot).await {
                    Ok(block) => {
                        let txs = decode_block(&block);
                        for tx in txs {
                            let intel = analyze_transaction(tx);
                            self.output.emit(intel);
                        }
                    }
                    Err(e) => {
                        warn!("Failed slot {}: {}", self.last_slot, e);
                    }
                }

                self.last_slot += 1;
            }

            sleep(Duration::from_millis(500)).await;
        }
    }
}
