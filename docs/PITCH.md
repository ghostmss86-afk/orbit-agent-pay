# Pitch — Orbit Agent Pay

## One-liner (tweetable)
**AI agents that finish work get paid on Stellar — with a SHA-256 attestation on Soroban judges can click.**

## The story SDF is already telling
Stellar's developer docs lead with **Agentic Payments**: x402 / MPP for HTTP-native, per-request settlement; agent wallets; CLI commands for AI agents; MCP (Raven). Full Orbit's mixtape repeats it: *agents got wallets*.

x402 answers “pay per API call.”  
**Orbit Agent Pay answers “pay per completed job.”**

## Demo (90 seconds)
1. `cargo test --workspace` — all green.  
2. `oap demo-e2e` — sponsor agent funds → worker agent submits hash → release.  
3. Open Testnet links in README — `init → fund → submit → release` events on-chain.  
4. Optional: `oap mcp-serve` shows agent-runtime tool surface.

## Metrics judges can verify
- Contract: `CALER3GKFNVYAI7M3TVVLRJNP7RWCLYDJEAM6RSU3T27JOXD7HWSKVHD`
- Result hash on-chain matches `sha256(orbit-agent-pay-testnet-deliverable)`
- Local: 13 contract tests + 4 CLI tests; clippy `-D warnings`

## Ask
1st place — and a reference primitive for agent job settlement next to x402/MPP.
