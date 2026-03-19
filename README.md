# Smart Contract Escrow for Freelancers (Soroban)

A Soroban smart contract project that implements an escrow-style workflow for freelance engagements on Stellar.

---

## ✅ Project Layout

This repository follows the Soroban recommended workspace layout.

```text
.
├── contracts
│   └── escrow              # Escrow contract implementation
│       ├── src
│       │   ├── lib.rs       # Contract implementation
│       │   └── test.rs      # Contract unit/integration tests
│       └── Cargo.toml       # Contract-specific Cargo config
├── Cargo.toml               # Workspace manifest (dependencies + members)
└── README.md
```

### Adding a new contract

1. Create a new folder under `contracts/` (for example, `contracts/escrow`).
2. Add a `Cargo.toml` (workspace member) and a `src/` directory.
3. Put your contract logic in `src/lib.rs` and tests in `src/test.rs`.

---

## 🛠️ Prerequisites

Make sure you have the following installed:

- **Rust toolchain** (with `cargo`)
- **Soroban CLI** (`stellar` command)
- **Target for Soroban wasm** (usually `wasm32v1-none`)

Example installation:

```bash
rustup target add wasm32v1-none
cargo install soroban-cli
```

> ⚠️ If you already have a Soroban workspace from the official template, your environment may already be configured.

---

## 🧪 Build & Test

### Build a contract

From the repo root:

```bash
stellar contract build
```

This outputs a `.wasm` file to:

```
target/wasm32v1-none/release/<contract_name>.wasm
```

### Run unit tests

From the repo root (runs the whole workspace):

```bash
cargo test
```

Or run tests for a specific contract:

```bash
cargo test --manifest-path contracts/escrow/Cargo.toml
```

---

## 🚀 Deploying a Contract

Example deployment to Testnet:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/escrow.wasm \
  --source-account <KEY_NAME_OR_ADDRESS> \
  --network testnet \
  --alias escrow
```

Replace `<KEY_NAME_OR_ADDRESS>` with your funded account (e.g., `alice` for local testing or a real key name for testnet).

---

## 🔍 Explore deployed contract (Testnet)

View the contract in Stellar Lab's Contract Explorer:

https://lab.stellar.org/smart-contracts/contract-explorer?$=network$id=testnet&label=Testnet&horizonUrl=https:////horizon-testnet.stellar.org&rpcUrl=https:////soroban-testnet.stellar.org&passphrase=Test%20SDF%20Network%20/;%20September%202015;&smartContracts$explorer$contractId=CAUHRM4HZARIN46ZRWOYA2YFQB2AB44FLLNZK4F64UFQK5DG4MD3S4ID;;

![Contract Explorer screenshot](assets/contract-explorer.png)

---

## 🧩 Project Tips

- Contracts are isolated; each contract should own its own `Cargo.toml` and use the workspace for dependency management.
- Use `stellar contract invoke` to call contract functions once deployed.
- For local testing, you can run a local Soroban network using `soroban`'s built-in local network tooling.

---

## 📚 Resources

- Soroban docs: https://soroban.stellar.org
- Soroban CLI reference: https://soroban.stellar.org/docs/cli
- Soroban development guide: https://soroban.stellar.org/docs/getting-started
- Stellar dev docs: https://developers.stellar.org

---

## 🔗 Deployment docs

For deployment details (flags, networks, keys), see the Soroban CLI docs:

https://soroban.stellar.org/docs/cli#contract-deploy