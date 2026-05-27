# Project Handoff

## Project Identity

Name: Self-Evolving Local Agent Runtime

Goal: Build a local, long-running, multi-agent runtime that can improve itself over time. The system should discover capability gaps, research possible improvements, create proposals, experiment safely, test/review changes, ask for approval when risk is high, and apply or roll back changes.

Target platforms: macOS first, Linux first-class, Windows not prioritized.

MVP tech stack:

- Rust 2021 for core runtime and CLI.
- Python 3 for worker agents.
- SQLite through SQLx for runtime state.
- TOML configuration.
- JSON-line stdin/stdout protocol for workers.

## Important Documents

- Design spec: [2026-05-27-self-evolving-agent-runtime-design.md](superpowers/specs/2026-05-27-self-evolving-agent-runtime-design.md)
- Implementation plan: [2026-05-27-self-evolving-agent-runtime-mvp.md](superpowers/plans/2026-05-27-self-evolving-agent-runtime-mvp.md)
- Verification record: [mvp-verification.md](mvp-verification.md)
- Worker protocol: [workers/README.md](../workers/README.md)

## Repository Layout

```text
Cargo.toml
Cargo.lock
crates/
  agentctl/
    src/main.rs
  runtime-core/
    src/
      capabilities.rs
      config.rs
      evolution.rs
      experiments.rs
      lib.rs
      messages.rs
      model_gateway.rs
      policy.rs
      proactive.rs
      recovery.rs
      store.rs
      supervisor.rs
      tool_gateway.rs
      user_context.rs
    tests/
workers/
  common/worker_protocol.py
  research_agent/main.py
  review_agent/main.py
  test_agent/main.py
configs/
  models.toml
  policy.toml
  proactive_assistance.toml
capabilities/
  installed/research-agent.toml
tests/python/test_worker_protocol.py
docs/
```

## Implemented MVP Capabilities

### Rust Core

`runtime-core` provides typed contracts and minimal managers:

- `messages.rs`: `Task`, `TaskStatus`, `RiskLevel`, `Proposal`.
- `store.rs`: `RuntimeStore`, SQLite schema, task insert/load, proposal insert/load.
- `policy.rs`: approval decisions for low-risk, high-risk, and sensitive target areas.
- `model_gateway.rs`: provider config parsing for OpenAI-compatible, DeepSeek, and Ollama.
- `capabilities.rs`: capability manifest parsing.
- `supervisor.rs`: invokes Python workers by JSON-line stdin/stdout.
- `evolution.rs`: creates a proposal from a shortfall via the research worker and persists it.
- `experiments.rs`: creates experiment directories with `report.json`.
- `recovery.rs`: models upgrade health decisions.
- `user_context.rs`: default vs. sensitive user context signal scopes.
- `proactive.rs`: proactive suggestion scoring and channel selection.

`agentctl` currently supports:

```bash
agentctl status
agentctl proposals list
agentctl proposals show <id>
agentctl proposals approve <id>
agentctl proposals reject <id>
agentctl mode research <mode>
```

The proposal and mode commands are placeholders that print acknowledgements. They do not yet read/write SQLite state.

### Python Workers

Workers read one JSON line from stdin and write one JSON line to stdout.

Implemented workers:

- `research_agent`: turns a shortfall reason into a low-risk proposal payload.
- `test_agent`: runs a command list and returns stdout/stderr/returncode.
- `review_agent`: flags core/recovery/policy paths as high risk.

### Config and Capability Examples

- `configs/models.toml`: OpenAI, DeepSeek, and Ollama examples.
- `configs/policy.toml`: risk policy defaults.
- `configs/proactive_assistance.toml`: proactive assistance defaults.
- `capabilities/installed/research-agent.toml`: example worker capability manifest.

## Current Verification Status

Last verified after Rust and pytest were installed:

```bash
cargo test
cargo fmt --check
python3 -m pytest -q
python3 -m unittest tests.python.test_worker_protocol
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research scheduled
git diff --check
```

All commands passed.

## Known Local State

The current worktree has one unrelated untracked note:

```text
Computer-Use-方案.md
```

Do not include it in runtime commits unless explicitly asked.

The `.gitignore` ignores:

```text
.DS_Store
target/
```

## What Is Still Missing

This MVP is a tested foundation, not the complete autonomous runtime.

Missing for a real runtime:

1. Long-running daemon or foreground runtime loop.
2. `agentctl start/stop/status` controlling a real process.
3. SQLite task queue polling, claim/ack/fail, retry, backoff, and dependencies.
4. Proposal state machine and real `agentctl proposals list/show/approve/reject`.
5. Model Gateway clients for OpenAI-compatible APIs, DeepSeek, and Ollama.
6. Tool Gateway permission enforcement for shell, filesystem, git, web, MCP, and Computer Use.
7. Real web research connector and source reliability scoring.
8. Coding Agent that generates patches in isolated experiments.
9. Test Agent integration with experiments.
10. Review Agent integration with policy decisions.
11. Apply/rollback mechanism for low-risk changes.
12. Recovery Launcher binary or service wrapper that starts active runtime versions.
13. Health checks and startup validation after candidate core upgrades.
14. User context collectors for workspace activity and runtime conversations.
15. Inbox, digest, and immediate alert delivery.
16. Capability registry loading from disk and enable/disable state.
17. Eval suites for proposal quality, research quality, model routing, memory, and proactive assistance.
18. Long-term memory/capability map.

## Recommended Next Milestone

Build `Runtime Loop v1`.

Objective: make the runtime actually run tasks from SQLite and create proposals without manual test harnesses.

Suggested scope:

1. Add `RuntimeStore::enqueue_task`, `claim_next_task`, and `complete_task`.
2. Add task status transitions with timestamps.
3. Add `agentctl task enqueue shortfall --reason <text>`.
4. Add `agentctl runtime once` to process one queued task.
5. Wire `research.shortfall` tasks to `EvolutionManager::create_shortfall_proposal`.
6. Add `agentctl proposals list/show` backed by SQLite.
7. Add tests for enqueue, claim, proposal creation, and CLI output.

This milestone turns the current skeleton into a minimal working runtime loop while preserving safety boundaries.

## Safety Rules to Preserve

1. All self-improvement starts as a proposal.
2. Active runtime code is not modified directly.
3. Experiments happen in isolated directories or worktrees.
4. Tests and review reports are required before applying changes.
5. Core, recovery, policy, permissions, credentials, and dependency changes require user approval.
6. Sensitive user context signals are opt-in.
7. External transmission of sensitive data requires confirmation.
8. Recovery/rollback must be designed before enabling core self-upgrades.

## Useful Commands

```bash
cargo test
cargo fmt --check
python3 -m pytest -q
python3 -m unittest tests.python.test_worker_protocol
cargo run -p agentctl -- status
```

Manual research worker check:

```bash
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
```

Inspect commits:

```bash
git log --oneline --decorate --max-count=20
```

Check local changes:

```bash
git status --short
```
