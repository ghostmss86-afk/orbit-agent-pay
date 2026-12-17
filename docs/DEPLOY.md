# Testnet deploy evidence

Network: **Stellar Testnet**  
Deployer (public only): `GCFVOPG6FWA5O5GDDOBPNF4O6G5BKSMXEABXZVHNJV4CQIFTHMEGDFTY`

## Canonical instance (full flow recorded)

**Contract ID:** `CALER3GKFNVYAI7M3TVVLRJNP7RWCLYDJEAM6RSU3T27JOXD7HWSKVHD`

| Step | Tx |
|------|-----|
| deploy | https://stellar.expert/explorer/testnet/tx/667c29cf0d7c56403d069d532d4c612d49cc23c9b87a7c89b311778191077bf2 |
| init | https://stellar.expert/explorer/testnet/tx/ede27a835ffd323b3ed0464f928522c2969bbaf7be8550a6812edfecdcc877ad |
| mark_funded | https://stellar.expert/explorer/testnet/tx/704457350b293791cb89a423b40e25715eadd5d14c317ed32df1a43bef1b9d23 |
| submit_result | https://stellar.expert/explorer/testnet/tx/290a1e5b8ad0938e1bef5b6fb20099c9b59892731a2941b87e04cdbef407f5ac |
| release | https://stellar.expert/explorer/testnet/tx/038f9829ccd35efef9e1bd86c0c5bdcb464e50cec7e9aa5dc6e353770862f73a |
| get_job | https://stellar.expert/explorer/testnet/tx/dcddfbc72334835f73b33427fd8b31b98d46ef53c02fa4bd50977d37f83c76e3 |

Machine-readable: [`evidence/testnet-proof.json`](evidence/testnet-proof.json)

Wasm hash: `9d3a1079a8a3040fac5f96d9d7fd642c341b8bb4aa78ddd187a37b0ff216d386`

## Rebuild / redeploy (no secrets in git)

```bash
stellar contract build --manifest-path contracts/agent_escrow/Cargo.toml
stellar contract deploy --wasm target/wasm32v1-none/release/agent_escrow.wasm \
  --source <YOUR_TESTNET_IDENTITY> --network testnet
```

Private keys live only under `~/.config/stellar/identity/` — never in this repository.
