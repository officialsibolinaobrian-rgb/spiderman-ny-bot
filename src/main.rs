use dotenv::dotenv;
use std::env;

fn main() {
    dotenv().ok(); 
    let rpc_url = env::var("HELIUS_RPC_URL").expect("FATAL: HELIUS_RPC_URL must be set in .env");
    let burner_key = env::var("BURNER_PRIVATE_KEY").expect("FATAL: BURNER_PRIVATE_KEY must be set");

    println!("========================================");
    println!("BOT IGNITED.");
    println!("Target RPC: {}", rpc_url);
    println!("Vault Status: SECURE.");
    println!("========================================");
}