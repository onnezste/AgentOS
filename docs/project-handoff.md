# Project Handoff

## Project Identity

Name: Self-Evolving Local Agent Runtime

Goal: Build a local, long-running, multi-agent runtime that can improve itself over time.

Status: **Ideal-state autonomous evolution complete.** The runtime self-audits on startup, researches the web (DuckDuckGo + GitHub), prioritizes gaps with optional LLM analysis, auto-enqueues improvements, generates patches, applies with backup, verifies with tests, rolls back on failure, and notifies via proactive inbox.

## Repository Layout

```text
Cargo.toml
crates/
  agentctl/          # CLI + daemon control
  runtime-core/      # Core runtime library
workers/             # Python JSON-line workers
configs/             # runtime, models, policy, proactive configs
capabilities/        # Installed capability manifests
schemas/proposals/   # Proposal JSON schema
state/               # Runtime DB, PID, experiments, backups, inbox (gitignored)
docs/
```

## Implemented Capabilities

### Runtime Core

- `runtime.rs` — task dispatch including `experiment.patch`, `proposal.apply`, `proposal.verify`
- `store.rs` — SQLite tasks, proposals, events, settings; `Verifying` proposal status
- `autonomous.rs` — `autonomous.cycle` orchestration on start + interval
- `audit.rs` — deep self-audit (workers, design checklist, TODO/FIXME)
- `web_research.rs` — DuckDuckGo + GitHub API with credibility scoring
- `gap_analysis.rs` — LLM JSON gap prioritization
- `patch_generator.rs` — LLM-driven patch generation into experiments
- `rollback.rs` — backup before apply, restore on verify failure
- `proactive_engine.rs` — inbox suggestions on failure, rollback, cycle complete
- `model_resolver.rs` — auto-detect model provider from environment
- `evolution.rs`, `experiments.rs`, `policy.rs`, `model_gateway.rs`, `tool_gateway.rs`, `recovery.rs`

### CLI (`agentctl`)

```bash
agentctl status
agentctl start | stop          # start triggers autonomous.cycle when enabled
agentctl runtime once | run
agentctl task enqueue-shortfall --reason <text>   # optional when autonomous enabled
agentctl task list
agentctl proposals list | show | approve | reject | apply
agentctl mode research <mode>
agentctl capabilities list
```

### Python Workers

- `research_agent` — shortfall to proposal
- `web_research_agent` — GitHub repository search
- `architect_agent` — improvement plan scaffold
- `coding_agent` — patch fallback when LLM unavailable
- `test_agent` — command execution for experiment validation
- `review_agent` — path-based risk review

## Autonomous Flow

```text
start → autonomous.cycle
  → SelfAuditor
  → WebResearchClient (DuckDuckGo + GitHub)
  → GapAnalyzer (LLM if provider available)
  → enqueue research.shortfall (top N gaps)
  → experiment.create → experiment.patch → experiment.test → experiment.review
  → proposal.apply (backup + patches, status → Verifying)
  → proposal.verify (pass → Applied; fail → rollback + proactive alert)
```

Configure in `configs/runtime.toml` under `[autonomous]`.

## Verification

```bash
cargo test
cargo fmt --check
python3 -m pytest -q
cargo run -p agentctl -- status
```

All commands pass on the current branch.

## Remaining Future Work

1. Live user context collectors (screen, browser, calendar)
2. Digest/immediate alert delivery channels beyond inbox file
3. Core binary hot-swap with health-checked Recovery Launcher upgrades
4. Computer Use tool adapter (see `Computer-Use-方案.md` research note)
5. Long-term memory / capability map
6. Eval suites for proposal quality and model routing

## Safety Rules to Preserve

1. All self-improvement starts as a proposal.
2. Active runtime code is not modified directly without backup.
3. Experiments happen in isolated directories.
4. Tests and review reports are required before applying changes; verify runs after apply.
5. Failed verification triggers rollback when `auto_rollback_on_verify_fail` is true.
6. Core, recovery, policy, permissions, credentials, and dependency changes require user approval.
