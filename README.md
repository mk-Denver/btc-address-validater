# BTC Address Validator

A lightweight command-line tool written in Rust to validate Bitcoin addresses and identify their type and network compatibility.

## Features

-  **Address Validation**: Verifies Bitcoin address format and structure
-  **Network Detection**: Validates addresses against specific Bitcoin networks
-  **Address Type Identification**: Distinguishes between different Bitcoin address formats:
  - Legacy (P2PKH) - Starting with `1`
  - Nested SegWit/Script Hash (P2SH) - Starting with `3`
  - Native SegWit v0 (P2WPKH/P2WSH) - Starting with `bc1q`
  - Taproot (P2TR) - Starting with `bc1p`
  - Future SegWit versions
- 🌐 **Multi-Network Support**: Test addresses against:
  - **mainnet** - Bitcoin mainnet (default)
  - **testnet** - Bitcoin testnet
  - **signet** - Bitcoin signet
  - **regtest** - Regression test network

## Prerequisites

- Rust 1.70 or later (edition 2024)
- Cargo

## Installation

Clone the repository and build the project:

```bash
git clone <repository-url>
cd btc-address-validater
cargo build --release
```

The compiled binary will be available at `target/release/btc-address-validater`

## Usage

### Basic Usage (Mainnet Validation)

```bash
cargo run -- "1A1z7agoat4JNFSvayuxEBr7aRQy4c3FT"
```

### Validate Against Specific Network

```bash
# Testnet address
cargo run -- --network testnet "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn"

# Signet address
cargo run -- --network signet "tb1qw508d6qejxtdg4y5r3zarvary0c5xw6kv8f3t4"

# Regtest address
cargo run -- --network regtest "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw6kxpjzsx"
```

### Using the Compiled Binary

```bash
./target/release/btc-address-validater "1A1z7agoat4JNFSvayuxEBr7aRQy4c3FT"
./target/release/btc-address-validater --network testnet "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn"
```

## Output Examples

**Valid Address:**
```
Testing address: 1A1z7agoat4JNFSvayuxEBr7aRQy4c3FT
Against network: Bitcoin
-----------------------------------
✅ VALID ADDRESS!
Type: Legacy (P2PKH)
```

**Invalid Address:**
```
Testing address: invalid_address
Against network: Bitcoin
-----------------------------------
❌ INVALID: Failed to decode address string.
Reason: [error details]
```

**Wrong Network:**
```
Testing address: mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn
Against network: Bitcoin
-----------------------------------
❌ INVALID: Address is structurally okay, but does not match the Bitcoin network.
```

## Command-Line Options

```
USAGE:
    btc-address-validater [OPTIONS] <ADDRESS>

ARGS:
    <ADDRESS>    The Bitcoin address to validate

OPTIONS:
    -n, --network <NETWORK>    Specify the network (mainnet, testnet, signet, regtest)
                               [default: mainnet]
    -h, --help                 Print help information
    -V, --version              Print version information
```

## Dependencies

- **bitcoin** (0.32.101) - Bitcoin address parsing and validation
- **clap** (4.6.1) - Command-line argument parsing

## How It Works

1. Parses command-line arguments (address and optional network)
2. Maps the network string to the appropriate Bitcoin network enum
3. Attempts to parse and validate the provided address
4. Validates that the address matches the specified network
5. Identifies and displays the address type
6. Provides user-friendly feedback with emoji indicators

## Examples of Valid Addresses

### Mainnet Addresses
- **P2PKH**: `1A1z7agoat4JNFSvayuxEBr7aRQy4c3FT`
- **P2SH**: `3J98t1WpEZ73CNmYviecrnyiWrnqRhWNLy`
- **SegWit v0**: `bc1qw508d6qejxtdg4y5r3zarvary0c5xw6kv8f3t4`
- **Taproot**: `bc1pw508d6qejxtdg4y5r3zarvary0c5xw6kwj6j3ex`

### Testnet Addresses
- **P2PKH**: `mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn`
- **SegWit v0**: `tb1qw508d6qejxtdg4y5r3zarvary0c5xw6kxpjzsx`

## Testing

Run tests with:

```bash
cargo test
```

Run with example addresses:

```bash
cargo run -- "1A1z7agoat4JNFSvayuxEBr7aRQy4c3FT"
cargo run -- --network testnet "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn"
```

## License

This project is provided as-is for educational and practical purposes.

## Support

For issues or questions, please check the project repository.
