#[derive(Debug)]
pub struct TransactionIntel {
    pub signature: String,
    pub instruction_count: usize,
    pub flagged: bool,
}
