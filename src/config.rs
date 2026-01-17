use std::env;

pub struct Config {
    pub rpc_url: String,
}

impl Config {
    pub fn load() -> Self {
        let rpc_url = env::var("SOLANA_RPC")
            .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());

        Self { rpc_url }
    }
}
