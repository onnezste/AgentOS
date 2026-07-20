# AgentOS

Local self-evolving agent runtime (Rust + Python workers).

## Quick commands

```bash
cargo test
python3 -m pytest -q
cargo run -p agentctl -- status
```

## Cursor Cloud specific instructions

This repo uses `.cursor/environment.json` and `.cursor/Dockerfile` for Cloud Agents.

### Required toolchain

- Rust **stable** (1.85+; edition2024 crates need recent Cargo)
- Python 3.12+
- `pkg-config` + `libssl-dev` (for `openssl-sys`)
- `pytest` (`python3 -m pip install --user pytest`)

### Verify after setup

```bash
cargo test
python3 -m pytest -q
```

### Secrets (optional)

Add via [Cloud Agents Secrets](https://cursor.com/dashboard/cloud-agents) if needed:

- `OPENAI_API_KEY` / `DEEPSEEK_API_KEY` — cloud model providers
- `GITHUB_TOKEN` — higher GitHub search rate limits for autonomous research

Ollama is configured in `configs/runtime.toml` but is optional in cloud VMs.

### Notes

- Runtime state lives under `state/` (gitignored).
- Do not commit secrets or `.env` files; use the dashboard Secrets tab.
