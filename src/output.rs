use crate::types::TransactionIntel;

pub trait OutputSink {
    fn emit(&self, intel: TransactionIntel);
}

pub struct ConsoleOutput;

impl ConsoleOutput {
    pub fn new() -> Self {
        Self
    }
}

impl OutputSink for ConsoleOutput {
    fn emit(&self, intel: TransactionIntel) {
        println!(
            "TX {} | instructions={} | flagged={}",
            intel.signature,
            intel.instruction_count,
            intel.flagged
        );
    }
}
