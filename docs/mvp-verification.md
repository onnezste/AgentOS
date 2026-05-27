# MVP Verification

This file records the verification commands for the first self-evolving agent runtime MVP.

## Rust

```bash
cargo test
```

Actual result on this machine:

```text
zsh:1: command not found: cargo
```

Rust tests could not be executed because the Rust toolchain is not available in the current environment.

## Python

```bash
python3 -m pytest -q
```

Actual result on this machine:

```text
/Applications/Xcode.app/Contents/Developer/usr/bin/python3: No module named pytest
```

Pytest could not be executed because it is not installed in the current environment.

Fallback verification using the Python standard library:

```bash
python3 -m unittest tests.python.test_worker_protocol
```

Actual result:

```text
..
----------------------------------------------------------------------
Ran 2 tests in 0.000s

OK
```

## Research Worker

```bash
printf '{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"manual check"}}\n' | python3 workers/research_agent/main.py
```

Actual result:

```json
{"task_id":"task-1","success":true,"payload":{"proposal":{"title":"Investigate shortfall: manual check","target_area":"workers/research_agent","risk_level":"low","evidence":{"reason":"manual check"}}},"error":null}
```

## CLI

```bash
cargo run -p agentctl -- status
cargo run -p agentctl -- proposals list
cargo run -p agentctl -- mode research scheduled
```

Actual result on this machine:

```text
zsh:1: command not found: cargo
```

The CLI could not be executed because the Rust toolchain is not available in the current environment.

## Static Checks

```bash
git diff --check
```

Actual result: passed with no whitespace errors.
