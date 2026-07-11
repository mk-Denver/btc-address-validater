use std::str::FromStr;
use bitcoin::{Address, Network};
use bitcoin::address::AddressData;
use clap::Parser;

/// A simple CLI tool to validate Bitcoin addresses
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The Bitcoin address to validate
    address: String,

    /// Optional: Specify the network (mainnet, testnet, signet, regtest). Defaults to mainnet.
    #[arg(short, long, default_value = "mainnet")]
    network: String,
}

fn main() {
    // 1. Parse the command line arguments
    let cli = Cli::parse();

    // 2. Map the string input to the bitcoin::Network enum
    let target_network = match cli.network.to_lowercase().as_str() {
        "mainnet" | "bitcoin" => Network::Bitcoin,
        "testnet" => Network::Testnet,
        "signet" => Network::Signet,
        "regtest" => Network::Regtest,
        _ => {
            eprintln!("❌ Invalid network specified. Use mainnet, testnet, signet, or regtest.");
            std::process::exit(1);
        }
    };

    println!("Testing address: {}", cli.address);
    println!("Against network: {:?}", target_network);
    println!("-----------------------------------");

    // 3. Parse and Validate
    match Address::from_str(&cli.address) {
        Ok(unchecked_address) => {
            match unchecked_address.require_network(target_network) {
                Ok(checked_address) => {
                    println!("✅ VALID ADDRESS!");

                    let address_data = checked_address.to_address_data();
                    match address_data {
                        AddressData::P2pkh { .. } => println!("Type: Legacy (P2PKH)"),
                        AddressData::P2sh { .. } => println!("Type: Nested SegWit / Script Hash (P2SH)"),
                        AddressData::Segwit { witness_program } => {
                            let version = witness_program.version().to_num();
                            if version == 0 {
                                println!("Type: Native SegWit (v0)");
                            } else if version == 1 {
                                println!("Type: Taproot (v1 - P2TR)");
                            } else {
                                println!("Type: Future SegWit Version ({})", version);
                            }
                        }
                        _ => println!("Type: Unknown new Bitcoin address format"),
                    }
                }
                Err(_) => println!("❌ INVALID: Address is structurally okay, but does not match the {:?} network.", target_network),
            }
        }
        Err(e) => {
            println!("❌ INVALID: Failed to decode address string.");
            println!("Reason: {}", e);
        }
    }
}