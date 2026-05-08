# Anchor Vue Devnet Suite

This workspace contains three Anchor programs and one Vue 3 frontend:

- `voting_system`: keypair-based Poll accounts
- `message_board`: keypair-based Message accounts
- `piggy_bank`: PDA-based SOL savings account

## 1. Install prerequisites

Install Solana CLI, Anchor CLI, Rust, Node.js, and npm.

## 2. Configure devnet

```bash
solana config set --url devnet
solana config set --keypair ~/.config/solana/id.json
solana airdrop 2
```

## 3. Generate and sync program IDs

Run one build first so Anchor creates the deploy keypairs, then sync those addresses into `declare_id!` and `Anchor.toml`.

```bash
anchor build
anchor keys list
anchor keys sync
anchor build
```

Then open `Anchor.toml` and make sure `[programs.devnet]` has the generated IDs. `anchor keys sync` also updates `declare_id!` in each Rust program.

## 4. Deploy programs

```bash
anchor deploy --provider.cluster devnet
```

## 5. Copy generated IDLs into the Vue app

```bash
mkdir -p app/src/idl
cp target/idl/*.json app/src/idl/
```

## 6. Create frontend env

```bash
cd app
cp .env.example .env
```

Set the three deployed program IDs in `app/.env`.

## 7. Run Vue frontend

```bash
npm install
npm run dev
```

Open the Vite URL, connect Phantom or Solflare on devnet, and use the nav menu.
