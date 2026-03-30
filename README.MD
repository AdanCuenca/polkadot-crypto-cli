# 🦀 Web3 Crypto CLI

A Rust-based Command Line Interface (CLI) built to demonstrate core cryptographic concepts within the Web3 and Substrate ecosystems.

This tool provides hands-on utilities for hashing, analyzing derivation paths, and generating native Polkadot addresses using Substrate primitives. It was specifically tested and validated against real Polkadot account derivation scenarios.

## 🛠️ Tech Stack

* **Language:** Rust
* **CLI Framework:** `clap`
* **Cryptography & Substrate Primitives:** `sp_core` (SR25519, SS58Codec), `sha2`, `hex`

## ⚙️ Features & Practical Examples

The following examples demonstrate the CLI's capability to natively parse Substrate URIs, including mnemonic phrases and their respective hard (`//`) or soft (`/`) derivation paths.

### 1. Base Polkadot Address Generation

Converts a mnemonic seed phrase into a cryptographic SR25519 pair, and formats the public key into a native Polkadot address (SS58 encoding with prefix 0).

```bash
cargo run -- address "note crumble earth silly follow curve mountain become slam north axis diamond"

# Expected Output: 
# 133kFRmL4rULnNZqCrpX22rZBqBWaaqXPVNbwTmhP9xqpoV1
```



## 2. Hard-Derived Account (High Security)

Appends a hard derivation path (`//pbax`) to the mnemonic URI. The `sp_core` library securely derives the child key.

**Bash**

```
cargo run -- address "note crumble earth silly follow curve mountain become slam north axis diamond//pbax"

# Expected Output: 
# 15DWbScTqRmCo4hTEuUGftH1RtXYc7hsi37bvgBreJxVGq8z
```

## 3. Soft-Derived Account (Public)

Appends a soft derivation path (`/pbax`) to the mnemonic URI, allowing for public derivation without exposing the master seed.

**Bash**

```
cargo run -- address "note crumble earth silly follow curve mountain become slam north axis diamond/pbax"

# Expected Output: 
# 13z9jtQkD3DfyisTnrVJXWKekzDNAUWqXPYxZbLGrhv8hXVq
```

## 4. SHA-256 Hashing (`hash`)

Generates a standard SHA-256 hash from any input string.

**Bash**

```
cargo run -- hash "Polkadot Blockchain Academy"
```

## Purpose

Developed as a proof-of-concept to deepen understanding of the cryptography powering the Polkadot network, specifically focusing on the `sp_core` library, SR25519 key pairs, and the exact mechanics behind HD (Hierarchical Deterministic) wallet derivations.
