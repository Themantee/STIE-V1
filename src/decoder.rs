use solana_transaction_status::{UiConfirmedBlock, UiTransaction};

pub fn decode_block(block: &UiConfirmedBlock) -> Vec<UiTransaction> {
    block.transactions
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|tx| tx.transaction)
        .collect()
}
