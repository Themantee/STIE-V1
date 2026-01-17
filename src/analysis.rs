use crate::types::TransactionIntel;
use solana_transaction_status::UiTransaction;

pub fn analyze_transaction(tx: UiTransaction) -> TransactionIntel {
    let signature = tx.signatures.get(0).cloned().unwrap_or_default();

    let instruction_count = tx
        .message
        .instructions
        .len();

    TransactionIntel {
        signature,
        instruction_count,
        flagged: instruction_count > 5,
    }
}
