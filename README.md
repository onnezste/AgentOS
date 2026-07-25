# Self-Evolving Local Agent Runtime

A local, self-evolving agent runtime for macOS and Linux. On startup it can audit itself, search the web for capability gaps, auto-enqueue improvements, generate patches (LLM or worker fallback), apply them with backup, verify with tests, and roll back on failure.

## Quick Start

```bash
cargo test
python3 -m pytest -q

# Start the background runtime loop (autonomous mode enabled by default)
cargo run -p agentctl -- start

# Inspect state
cargo run -p agentctl -- status
cargo run -p agentctl -- task list
cargo run -p agentctl -- proposals list

# Manual shortfall (optional when autonomous is enabled)
cargo run -p agentctl -- task enqueue-shortfall --reason "research worker output quality is low"
cargo run -p agentctl -- runtime once

# Stop the runtime
cargo run -p agentctl -- stop
```

## Autonomous Self-Evolution

When `[autonomous] enabled = true` in `configs/runtime.toml`, the runtime schedules `autonomous.cycle` on start and periodically:

1. **Self-audit** — scans workers, design checklist, TODO/FIXME, stubs
2. **Web research** — DuckDuckGo + optional GitHub API (set `GITHUB_TOKEN` for higher limits)
3. **Gap analysis** — LLM JSON prioritization when a model provider is available
4. **Auto-enqueue** — top gaps become `research.shortfall` tasks (no manual enqueue required)

Full pipeline:

```text
autonomous.cycle
  → research.shortfall
  → experiment.create
  → experiment.patch (PatchGenerator LLM or coding_agent fallback)
  → experiment.test
  → experiment.review
  → proposal.apply (backup + apply patches → Verifying)
  → proposal.verify (tests pass → Applied; fail → rollback + proactive inbox alert)
```

Model providers are resolved from `configs/models.toml` and environment:

- `OPENAI_API_KEY` / `DEEPSEEK_API_KEY` for cloud providers
- Local **Ollama** (default in `runtime.toml`) when running

## Architecture

```text
agentctl CLI
  └─ Runtime loop (Rust)
       ├─ SQLite task/proposal/event store
       ├─ AutonomousEvolution (audit + web + gap analysis)
       ├─ PatchGenerator + Rollback
       ├─ ProactiveEngine (inbox on failure/rollback)
       ├─ Policy engine
       ├─ Tool gateway (shell allowlist)
       ├─ Model gateway (OpenAI-compatible / Ollama)
       ├─ Capability registry
       ├─ Experiment manager
       ├─ Recovery launcher
       └─ Python workers (JSON-line stdin/stdout)
            ├─ research_agent
            ├─ web_research_agent
            ├─ architect_agent
            ├─ coding_agent
            ├─ test_agent
            └─ review_agent
```

## End-to-End Evolution Flow

1. Gap detected (autonomous cycle or manual `research.shortfall`).
2. Research worker creates a proposal and stores it in SQLite.
3. `experiment.create` creates an isolated experiment directory.
4. `experiment.patch` generates patches via LLM or coding worker.
5. `experiment.test` runs allowlisted validation commands (`cargo test`, `pytest`).
6. `experiment.review` produces a risk report.
7. Low-risk proposals are auto-approved and enqueued for `proposal.apply`.
8. Apply backs up files, writes patches, enqueues `proposal.verify`.
9. Verify runs tests; on failure, auto-rollback (if enabled) and proactive inbox notification.

High-risk or sensitive target areas require explicit approval:

```bash
cargo run -p agentctl -- proposals approve <proposal-id>
cargo run -p agentctl -- proposals apply <proposal-id>
```

## CLI Reference

| Command | Description |
|---------|-------------|
| `agentctl status` | Runtime health, queue size, research mode |
| `agentctl start` | Start background runtime loop (+ autonomous cycle) |
| `agentctl stop` | Stop background runtime |
| `agentctl runtime once` | Process one queued task |
| `agentctl runtime run` | Foreground runtime loop |
| `agentctl task enqueue-shortfall --reason <text>` | Queue shortfall research manually |
| `agentctl task list` | List recent tasks |
| `agentctl proposals list/show/approve/reject/apply` | Proposal lifecycle |
| `agentctl mode research <mode>` | Persist research mode setting |
| `agentctl capabilities list` | List installed capability manifests |

## Configuration

- `configs/runtime.toml` — data paths, poll interval, shell allowlist, **autonomous** settings
- `configs/models.toml` — OpenAI-compatible, DeepSeek, Ollama providers
- `configs/policy.toml` — risk and approval defaults
- `configs/proactive_assistance.toml` — proactive assistance defaults

Key autonomous settings:

```toml
[autonomous]
enabled = true
audit_on_start = true
web_search_enabled = true
github_search_enabled = true
use_model_for_analysis = true
use_model_for_patches = true
auto_rollback_on_verify_fail = true
max_gaps_per_cycle = 3
model_provider = "ollama"  # auto-detected if unset and env available
```

Runtime state is stored under `state/` (SQLite DB, PID file, experiments, applied markers, backups, inbox).

## Documentation

1. [Design spec](docs/superpowers/specs/2026-05-27-self-evolving-agent-runtime-design.md)
2. [MVP implementation plan](docs/superpowers/plans/2026-05-27-self-evolving-agent-runtime-mvp.md)
3. [Project handoff](docs/project-handoff.md)
4. [Verification record](docs/mvp-verification.md)
5. [AI Code Infinite Canvas design](docs/superpowers/specs/2026-07-25-ai-code-infinite-canvas-design.md) (standalone product design; not part of the runtime)

## Safety Rules

1. All self-improvement starts as a proposal.
2. Experiments run in isolated directories.
3. Tests and review are required before apply; verify runs after apply.
4. Failed verification triggers backup restore when `auto_rollback_on_verify_fail` is true.
5. Core, recovery, policy, permissions, and credentials changes require user approval.
6. Shell, network, MCP, and Computer Use permissions are gated by the tool gateway.

## Notes

- `Computer-Use-方案.md` is an unrelated research note about efficient Computer Use and is not part of the runtime implementation.
- Model gateway HTTP clients are implemented; live model calls require valid provider credentials or a running Ollama instance.
- Proactive collectors (screen, browser, calendar) are config-only; inbox notifications fire on task failure, rollback, and autonomous cycle completion.
