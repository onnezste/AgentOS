# MVP Verification

This file records the verification commands for the first self-evolving agent runtime MVP.

## Rust

```bash
cargo test
```

Actual result:

```text
test result: ok
capabilities_test: 1 passed
evolution_test: 1 passed
experiments_test: 1 passed
messages_test: 4 passed
model_gateway_test: 1 passed
policy_test: 3 passed
proactive_test: 3 passed
recovery_test: 2 passed
smoke: 1 passed
store_test: 1 passed
supervisor_test: 1 passed
```

## Formatting

```bash
cargo fmt --check
```

Actual result: passed.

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

Actual results:

```text
self-evolving-agent-runtime
proposal listing will use the runtime store
research mode set request: scheduled
```

## Static Checks

```bash
git diff --check
```

Actual result: passed with no whitespace errors.
