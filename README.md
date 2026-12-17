# Orbit Agent Pay (OAP)

**Stellar Hacks: Full Orbit** — agent-native job escrow on Soroban.

> Built to be the post-hackathon tweet SDF wants: *AI agents that get paid for verified work on Stellar — clone, run, check the Testnet txs.*

## Why this matches Stellar's 2026 push

Official Stellar docs now center **[Agentic Payments](https://developers.stellar.org/docs/build/agentic-payments)** — HTTP-native, machine-to-machine settlement via **x402** and **MPP**, with agent wallets and CLI tooling for AI. Full Orbit's own mixtape calls out the same track: *“Agents got wallets. x402 and MPP payments are live… Stellar CLI has commands built for AI agents… Raven MCP server.”*

Orbit Agent Pay is a **judge-verifiable Soroban primitive** for that story:

1. Sponsor agent opens & funds a job  
2. Worker agent attests work with `sha256(deliverable)` on-chain  
3. Sponsor releases — or capital refunds on timeout  

It sits next to x402/MPP (per-request API cash) as the **job-settlement layer** agents need after they finish real work.

## Live Testnet proof (Working product)

| Item | Value |
|------|--------|
| **Contract ID** | [`CALER3GKFNVYAI7M3TVVLRJNP7RWCLYDJEAM6RSU3T27JOXD7HWSKVHD`](https://stellar.expert/explorer/testnet/contract/CALER3GKFNVYAI7M3TVVLRJNP7RWCLYDJEAM6RSU3T27JOXD7HWSKVHD) |
| Lab | https://lab.stellar.org/r/testnet/contract/CALER3GKFNVYAI7M3TVVLRJNP7RWCLYDJEAM6RSU3T27JOXD7HWSKVHD |
| init | https://stellar.expert/explorer/testnet/tx/ede27a835ffd323b3ed0464f928522c2969bbaf7be8550a6812edfecdcc877ad |
| mark_funded | https://stellar.expert/explorer/testnet/tx/704457350b293791cb89a423b40e25715eadd5d14c317ed32df1a43bef1b9d23 |
| submit_result | https://stellar.expert/explorer/testnet/tx/290a1e5b8ad0938e1bef5b6fb20099c9b59892731a2941b87e04cdbef407f5ac |
| release | https://stellar.expert/explorer/testnet/tx/038f9829ccd35efef9e1bd86c0c5bdcb464e50cec7e9aa5dc6e353770862f73a |
| get_job | https://stellar.expert/explorer/testnet/tx/dcddfbc72334835f73b33427fd8b31b98d46ef53c02fa4bd50977d37f83c76e3 |

Full JSON: [`docs/evidence/testnet-proof.json`](docs/evidence/testnet-proof.json)

## Rubric map (Full Orbit Official Rules)

| Rubric | /100 | How we hit it |
|--------|------|----------------|
| Working product | 30 | `cargo test` + `oap demo-e2e` + **real Testnet txs above** |
| Innovation | 25 | Result-hash attestation + `oap mcp-serve` agent tools (not another swap) |
| Market fit | 25 | Directly implements the Agentic Payments / agent-wallet narrative SDF is shipping |
| Code quality | 20 | Rust workspace, clippy `-D warnings`, MIT, no secrets in repo |

## Quick start (~60 seconds)

```bash
cargo test --workspace
cargo build -p orbit-agent-pay --release
./target/release/oap demo-e2e
./target/release/oap scorecard
# optional MCP tool loop for agent runtimes:
# ./target/release/oap mcp-serve
open docs/panel.html   # zero-dep static storyboard
```

## Architecture

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) (Mermaid sequence) and [`docs/PITCH.md`](docs/PITCH.md).

```
contracts/agent_escrow  → Soroban state machine
cli (oap)               → JSON CLI + MCP tools + demo-e2e
docs/                   → pitch, deploy, evidence, panel
```

## Compliance

Single identity. Real Testnet evidence only. No borrowed txs, no multi-account farming.

## License

MIT
