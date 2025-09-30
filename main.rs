// main.rs
// Rust example using ethers-rs to fetch the current Ethereum block number
use ethers::prelude::*;
use std::convert::TryFrom;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to Ethereum via Infura
    let provider = Provider::<Http>::try_from("https://mainnet.infura.io/v3/YOUR_INFURA_PROJECT_ID")?;
    let block_number = provider.get_block_number().await?;
    println!("Current Ethereum block number: {}", block_number);
    Ok(())
}
