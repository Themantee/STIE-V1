use anyhow::Result;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_transaction_status::{UiConfirmedBlock, UiTransactionEncoding};

pub struct RpcLayer {
    client: RpcClient,
}

impl RpcLayer {
    pub fn new(url: &str) -> Result<Self> {
        Ok(Self {
            client: RpcClient::new(url.to_string()),
        })
    }

    pub async fn get_latest_slot(&self) -> Result<u64> {
        Ok(self.client.get_slot().await?)
    }

    pub async fn get_block(&self, slot: u64) -> Result<UiConfirmedBlock> {
        let block = self.client
            .get_block_with_encoding(slot, UiTransactionEncoding::Json)
            .await?;

        Ok(block)
    }
}
