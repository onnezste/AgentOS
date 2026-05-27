# MVP Verification

This file records verification for the self-evolving agent runtime.

## Rust

```bash
cargo test
cargo fmt --check
```

Expected: all Rust integration tests pass (store queue, runtime loop, tool gateway, config, evolution, supervisor, etc.).

## Python

```bash
python3 -m pytest -q
python3 -m unittest tests.python.test_worker_protocol
```

Expected: all Python tests pass.

## Runtime Loop

```bash
cargo run -p agentctl -- task enqueue-shortfall --reason "manual check"
cargo run -p agentctl -- runtime once
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- status
```

Expected:

- Task is queued and processed through proposal/experiment/test/review/apply chain.
- At least one proposal appears in SQLite.
- Low-risk proposals reach `applied` status automatically when tests pass.

## Daemon Lifecycle

```bash
cargo run -p agentctl -- start
cargo run -p agentctl -- status
cargo run -p agentctl -- stop
```

Expected: runtime reports `running` while started, then `stopped` after stop.

## Research Worker

```bash
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
```

Expected: JSON response with `success: true` and a low-risk proposal payload.
