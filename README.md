# BTC Address Validator

A command-line tool written in Rust to validate Bitcoin addresses and identify their type and network compatibility.

## Features

- Address validation: verifies Bitcoin address format and structure
- Network detection: validates addresses against specific Bitcoin networks
- Address type identification: distinguishes between different Bitcoin address formats:
  - Legacy (P2PKH) - starting with `1`
  - Nested SegWit/Script Hash (P2SH) - starting with `3`
  - Native SegWit v0 (P2WPKH/P2WSH) - starting with `bc1q`
  - Taproot (P2TR) - starting with `bc1p`
  - Future SegWit versions
- Multi-network support: test addresses against mainnet, testnet, signet, or regtest

## Prerequisites

- Rust 1.85 or later (edition 2024)
- Cargo

## Installation

Clone the repository and build the project:

```bash
git clone <repository-url>
cd btc-address-validator
cargo build --release
```

The compiled binary will be available at `target/release/btc-address-validator`.

## Usage

### Basic Usage (Mainnet Validation)

```bash
cargo run -- "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
```

### Validate Against Specific Network

```bash
cargo run -- --network testnet "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn"
cargo run -- --network signet "tb1qw508d6qejxtdg4y5r3zarvary0c5xw6kv8f3t4"
cargo run -- --network regtest "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw6kxpjzsx"
```

### Using the Compiled Binary

```bash
./target/release/btc-address-validator "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
./target/release/btc-address-validator --network testnet "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn"
```

## Output Examples

**Valid Address:**
```
Address: 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa
Network: mainnet
-----------------------------------
VALID
Type:   Legacy (P2PKH)
```

**Invalid Address:**
```
Address: invalid_address
Network: mainnet
-----------------------------------
INVALID: Failed to decode address string: ...
```

**Wrong Network:**
```
Address: mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn
Network: mainnet
-----------------------------------
INVALID: Address does not match the Bitcoin network
```

## Command-Line Options

```
USAGE:
    btc-address-validator [OPTIONS] <ADDRESS>

ARGS:
    <ADDRESS>    The Bitcoin address to validate

OPTIONS:
    -n, --network <NETWORK>    Specify the network (mainnet, testnet, signet, regtest)
                               [default: mainnet]
    -h, --help                 Print help information
    -V, --version              Print version information
```

## Library Usage

The core validation logic is exposed as a library. You can use it programmatically:

```rust
use btc_address_validator::{validate, NetworkName, AddressType};

let result = validate("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", NetworkName::Mainnet);
match result {
    Ok(r) => println!("Valid! Type: {}", r.address_type),
    Err(e) => println!("Invalid: {}", e),
}
```

## Testing

Run tests with:

```bash
cargo test
```

## Examples of Valid Addresses

### Mainnet Addresses
- **P2PKH**: `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`
- **P2SH**: `3J98t1WpEZ73CNmYviecrnyiWrnqRhWNLy`
- **SegWit v0**: `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`
- **Taproot**: `bc1pw508d6qejxtdg4y5r3zarvary0c5xw6kwj6j3ex`

### Testnet Addresses
- **P2PKH**: `mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn`
- **SegWit v0**: `tb1qw508d6qejxtdg4y5r3zarvary0c5xw6kxpjzsx`

## Dependencies

- **bitcoin** (0.32.101) - Bitcoin address parsing and validation
- **clap** (4.6.1) - Command-line argument parsing

## License

This project is provided as-is for educational and practical purposes.
