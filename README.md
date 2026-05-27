# Self-Evolving Local Agent Runtime

This repository contains the MVP for a local, self-evolving agent runtime designed for macOS and Linux. The long-term goal is a continuously running multi-agent system that can understand the user's situation, discover its own capability gaps, propose improvements, test changes in isolation, and safely upgrade itself.

## Current Status

The MVP skeleton is implemented and verified. It is not yet a fully autonomous daemon.

Implemented:

- Rust workspace with `runtime-core` and `agentctl`.
- SQLite-backed task/proposal/event schema.
- Python worker JSON-line protocol.
- Research, test, and review worker stubs.
- Rust supervisor that invokes Python workers.
- Shortfall-to-proposal evolution path.
- Capability manifest support.
- Model provider config for OpenAI-compatible APIs, DeepSeek, and Ollama.
- Policy gate for low-risk vs. user-approved changes.
- Experiment directory manager.
- Recovery upgrade decision model.
- User context and proactive assistance policy model.
- MVP verification documentation.

Not yet implemented:

- Real daemon lifecycle with `agentctl start/stop`.
- Real queue polling and worker claim/ack/retry loop.
- Real proposal database CLI for list/show/approve/reject.
- Real model API calls.
- Real web research.
- Real patch generation/application.
- Real launcher process that restarts upgraded core binaries.
- Full permission enforcement and sandboxing.

## Start Here

Read these files in order:

1. [Design spec](docs/superpowers/specs/2026-05-27-self-evolving-agent-runtime-design.md)
2. [MVP implementation plan](docs/superpowers/plans/2026-05-27-self-evolving-agent-runtime-mvp.md)
3. [Project handoff](docs/project-handoff.md)
4. [Verification record](docs/mvp-verification.md)

## Verify

```bash
cargo test
cargo fmt --check
python3 -m pytest -q
python3 -m unittest tests.python.test_worker_protocol
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research scheduled
```

Expected: all commands pass. `agentctl` commands currently print MVP placeholder acknowledgements.

## Current Branch

Development is on:

```text
codex/self-evolving-agent-runtime-mvp
```

The latest implementation verification commit before these handoff docs is:

```text
bb82d13 docs: record pytest verification
```

## Notes for Future AI Agents

- Do not treat this MVP as a complete autonomous runtime. It is a tested foundation.
- Preserve the safety rule: every evolution must be traceable, testable, reviewable, reversible, and policy-gated.
- Do not bypass proposal, experiment, test, review, and rollback design when adding self-modification.
- `Computer-Use-方案.md` is an unrelated research note and is currently untracked.
