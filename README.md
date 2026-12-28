# 🛰️ Orbit Receipts — Stellar Invoice Verifier

**Live demo:** https://kemodjoni.github.io/orbit-receipts-stellar/

Freelancers and small merchants get paid in XLM, but proving *which* payment settled *which* invoice is manual: screenshots, explorer tabs, and guesswork. Orbit Receipts turns a Stellar memo into an invoice ID: create a SEP-7 payment request, share it, and later verify settlement against live Stellar data in one click. Verification is **read-only** — no wallet connection, no keys, nothing that can move funds — so a bookkeeper, a client, or a judge can check payment status safely.

Built for **Stellar Hacks: Full Orbit** (Dec 2026).

## What works today (verified on testnet, 2026-12-28)

- **Create invoice** → SEP-7 `web+stellar:pay?...` URI (destination, amount, asset, `MEMO_TEXT` invoice ID, testnet passphrase when applicable) plus a shareable verification link that re-opens the app pre-filled.
- **Verify by transaction hash** → fetches the transaction and its payments from Horizon and returns ✅ PAID only when the transaction succeeded *and* a payment matches destination + amount + asset *and* the on-chain memo equals the invoice ID. Otherwise it says exactly which part mismatched.
- **Verify by scanning** → leave the hash empty and it scans the 50 most recent payments to the destination account, fetching each candidate transaction to compare memos, and reports PAID / NOT PAID YET.
- **Live network panel** → latest ledger and base fee from Horizon, plus `getLatestLedger` / `getNetwork` from Soroban RPC. Observed live: Horizon testnet ledger **6483898** (2026-12-28T07:32:31Z), Soroban RPC testnet ledger 6483898, protocol **30**, passphrase `Test SDF Network ; September 2015`.
- **Account lookup** → balances and sequence for any G-address.
- **Load latest testnet tx** button for a quick smoke test. Example transaction read through the app: `b83ee5928b0637e168a90a7bc9a347d0743e4b7037f53af97c71e237cb06ab28` (testnet ledger 6483899, successful). This is a public testnet transaction used only to prove the read path; it is not a payment to this project.
- Native XLM, USDC-with-issuer, and custom `CODE:ISSUER` assets; testnet by default, mainnet read-only selectable.

## Run it

No build step, no dependencies, no environment variables, no secrets.

```bash
git clone https://github.com/kemodjoni/orbit-receipts-stellar.git
cd orbit-receipts-stellar
python3 -m http.server 8000
# open http://localhost:8000
```

Or just open `index.html` in a browser, or use the live demo above.

### Try the verification flow (2 minutes)

1. Open the demo. The status panel should load live Horizon + Soroban RPC testnet data automatically.
2. Click **Load latest testnet tx** — a real, current testnet hash appears.
3. Fill the invoice form with any destination/amount/memo and click **Verify** — you should get an honest ❌ NOT a match breakdown (that tx was not paying your invoice).
4. To see ✅ PAID: pay your own testnet invoice from any Stellar testnet wallet using the SEP-7 URI (fund a testnet account via Friendbot from your own wallet), then verify with that transaction hash, or clear the hash and scan.

## Soroban contract: milestone vault

`contracts/milestone_vault` is a Rust Soroban contract for the escrow version of the same workflow: admin creates a milestone (payee, amount, title = invoice ID), a funder deposits a token amount into the vault, and the admin releases it to the payee on acceptance or refunds the funder. Functions: `initialize(admin, token)`, `create(payee, amount, title) -> id`, `fund(id, funder)`, `release(id)`, `refund(id)`, `get(id)`, `count()`.

```bash
cd contracts/milestone_vault
cargo test
stellar contract build
# Deploying requires signing with your own funded testnet keypair:
# stellar contract deploy --wasm target/wasm32v1-none/release/milestone_vault.wasm --source <your-identity> --network testnet
```

**Honest status:** the contract is source-complete with a unit test, but it is **not deployed** and has no contract ID yet, because deployment requires creating/signing with a wallet keypair, which the project owner reserved to do themselves. The web app above is the working, verifiable product on Stellar testnet today; the contract is the next step, not a claim.

## How it works

- Single static `index.html` (vanilla JS, zero dependencies) talking directly to public endpoints:
  - Horizon testnet `https://horizon-testnet.stellar.org`, mainnet `https://horizon.stellar.org`
  - Soroban RPC testnet `https://soroban-testnet.stellar.org`, mainnet `https://mainnet.sorobanrpc.com`
- SEP-7 URI construction with `URLSearchParams`; memo validated against Stellar's 28-byte text-memo limit; G-address format validated before any request.
- Amount comparison uses a 1e-7 tolerance (one stroop) to avoid float formatting traps.

## Roadmap

- Deploy milestone vault to testnet and wire the app to create/fund/release milestones via wallet signing (owner-signed).
- QR code rendering for the SEP-7 URI, invoice history in localStorage, CSV export for bookkeeping.
- SEP-24 anchor off-ramp links so merchants can cash out verified invoices.

## License

MIT — see `LICENSE`.
