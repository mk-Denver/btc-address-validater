use std::process;

use clap::Parser;

use btc_address_validator::{validate, NetworkName};

#[derive(Parser)]
#[command(version, about = "A CLI tool to validate Bitcoin addresses")]
struct Cli {
    address: String,

    #[arg(short, long, default_value = "mainnet")]
    network: String,
}

fn main() {
    let cli = Cli::parse();

    let network: NetworkName = match cli.network.parse() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    println!("Address: {}", cli.address);
    println!("Network: {}", network);
    println!("-----------------------------------");

    match validate(&cli.address, network) {
        Ok(result) => {
            println!("VALID");
            println!("Type:   {}", result.address_type);
        }
        Err(e) => {
            println!("INVALID: {}", e);
        }
    }
}
