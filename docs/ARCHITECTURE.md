# Architecture — Orbit Agent Pay

## Agent payment flow

```mermaid
sequenceDiagram
    participant Sponsor as Sponsor Agent
    participant OAP as oap CLI / MCP
    participant Chain as Soroban Escrow
    participant Worker as Worker Agent

    Sponsor->>OAP: create + fund job
    OAP->>Chain: init / mark_funded
    Worker->>OAP: hash(deliverable)
    Worker->>Chain: submit_result(sha256)
    Sponsor->>OAP: verify off-chain
    Sponsor->>Chain: release
    Note over Chain: Or refund on timeout if never submitted
```

## Components

| Piece | Role |
|-------|------|
| `contracts/agent_escrow` | On-chain state machine + events |
| `oap` CLI | Human + agent JSON interface |
| `oap mcp-serve` | stdin/stdout MCP tools for agent runtimes |
| `oap demo-e2e` | One-command two-agent story |

## Why judges care

- **Working**: clone → `cargo test` / `oap demo-e2e` / testnet txs
- **Innovation**: attestation hash + MCP tools, not a swap clone
- **Market fit**: agents that ship work need trust-minimized payout
- **Code quality**: Rust, tests, clippy, no secrets in repo
