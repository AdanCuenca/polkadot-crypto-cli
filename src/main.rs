use clap::{Parser, Subcommand};
use sha2::{Sha256, Digest};
use hex;
use sp_core::crypto::Ss58Codec;
use sp_core::sr25519::Pair;
use sp_core::Pair as TraitPair;

/// A simple CLI to demonstrate Web3 Cryptography concepts
#[derive(Parser)]
#[command(name = "CryptoCLI")]
#[command(about = "Demonstrates Hashing, Derivation and Polkadot Addresses", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generates a SHA-256 hash from a given string
    Hash {
        /// The input text to hash
        input: String,
    },
    /// Analyzes a BIP-44 derivation path (Hardened vs Soft)
    Derive {
        /// The derivation path (e.g., m/44'/60'/0'/0/0)
        path: String,
    },
    /// Generates a real Polkadot address from a seed phrase
    Address {
        /// The 12 or 24 word mnemonic phrase
        phrase: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Hash { input } => {
            let mut hasher = Sha256::new();
            hasher.update(input);
            let result = hasher.finalize();
            println!("SHA-256 Hash Generator");
            println!("Input text: {}", input);
            println!("Hash Output: {}", hex::encode(result));
        }
        Commands::Derive { path } => {
            println!("Account Derivation Path Analyzer");
            println!("Analyzing path: {}", path);
            println!("------------------------------------------------");
            let levels: Vec<&str> = path.split('/').collect();
            for (index, level) in levels.iter().enumerate() {
                if *level == "m" {
                    println!("Level {}: [{}] -> Master Seed (Root)", index, level);
                    continue;
                }
                if level.contains('\'') {
                    println!("Level {}: [{}] -> HARDENED Derivation (High Security)", index, level);
                } else {
                    println!("Level {}: [{}] -> SOFT/NORMAL Derivation (Public)", index, level);
                }
            }
            println!("------------------------------------------------");
        }
        Commands::Address { phrase } => {
            println!("Polkadot Address Generator (SR25519)");
            println!("Input Phrase: {}", phrase);
            
            // 1. Convert mnemonic to sr25519 cryptographic pair
            match Pair::from_string(phrase, None) {
                Ok(pair) => {
                    let public_key = pair.public();
                    
                    // 2. Format as Polkadot native address (Prefix 0)
                    let address = public_key.to_ss58check_with_version(
                        sp_core::crypto::Ss58AddressFormatRegistry::PolkadotAccount.into()
                    );
                    
                    println!("Polkadot Address: {}", address);
                },
                Err(_) => {
                    println!("Error: Invalid seed phrase or format.");
                }
            }
        }
    }
}