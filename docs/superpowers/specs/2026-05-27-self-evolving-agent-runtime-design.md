# Self-Evolving Local Agent Runtime Design

## Purpose

Build a long-running local agent runtime for macOS and Linux. The runtime must continuously improve its own abilities, understand the user's current situation, and proactively offer useful help. It must be able to evolve every part of itself, including workers, policies, plugins, tools, core runtime modules, and eventually its own architecture.

The system's central rule is:

> Everything may evolve, but every evolution must be traceable, testable, reviewable, reversible, and subject to the correct approval policy.

## MVP Scope

The MVP runs locally on macOS first, with Linux as a first-class target. Windows compatibility is not a priority.

The MVP uses:

- Rust for the core runtime.
- Python for intelligent workers.
- SQLite for event, state, proposal, and audit storage.
- CLI, configuration files, logs, and proposal documents for interaction.
- OpenAI-compatible providers, DeepSeek, and Ollama through a model gateway.

The MVP does not include a Web UI. A visual console can be added later by the runtime itself as a normal capability expansion.

## Core Objectives

1. Run continuously as a local daemon-like process.
2. Coordinate multiple specialized agents.
3. Record tasks, results, failures, costs, and user interventions.
4. Discover capability gaps from real use.
5. Search external sources for new techniques, tools, models, and architectures.
6. Compare candidate improvements against the runtime's current abilities.
7. Generate structured upgrade proposals.
8. Implement candidate changes in isolated experiments.
9. Test, benchmark, review, and risk-score every change.
10. Apply approved changes with health monitoring and rollback.
11. Understand the user's current context and proactively suggest useful help.
12. Support future extension without requiring architecture rewrites.
13. Support core upgrades with automatic restart and recovery.

## High-Level Architecture

```text
Rust Core Runtime
  ├─ Orchestrator
  ├─ Agent Supervisor
  ├─ Message Bus
  ├─ SQLite Event Store
  ├─ Model Gateway
  ├─ Tool Gateway
  ├─ Policy Engine
  ├─ Capability Registry
  ├─ Evolution Manager
  ├─ Experiment Manager
  ├─ User Context Engine
  ├─ Proactive Assistance Engine
  ├─ Health Monitor
  ├─ Upgrade Manager
  └─ Recovery Launcher

Python Workers
  ├─ Research Agent
  ├─ Architect Agent
  ├─ Coding Agent
  ├─ Review Agent
  ├─ Test Agent
  ├─ Release Agent
  ├─ Memory Agent
  ├─ Security Agent
  └─ Watchdog Agent
```

The Rust core owns lifecycle, permissions, messaging, persistence, upgrades, and recovery. Python workers own research, reasoning, implementation, testing, review, and memory tasks.

## Design Principle: Open-Ended Extensibility

The runtime must not assume that future capabilities will fit one fixed extension type. It must support several extension shapes behind stable contracts:

- Worker agents, running as isolated child processes.
- Tools, exposed through the Tool Gateway.
- Model providers, exposed through the Model Gateway.
- Policies, loaded as versioned configuration or policy modules.
- Prompts and behavior strategies.
- Evaluations and benchmarks.
- Memory providers and schemas.
- Connectors for browser, files, calendar, messages, shell, MCP, Computer Use, or future systems.
- Core modules, upgraded through controlled runtime release flow.

The preferred design is a hybrid of modular architecture and plugin-style capability registration:

```text
Stable Core Contracts
  ↓
Capability Registry
  ↓
Versioned Capability Manifests
  ↓
Process-Isolated Workers / Tool Adapters / Model Adapters / Policies
  ↓
Evaluations, Health Checks, Rollback Hooks
```

This avoids locking the runtime into only "plugins" or only "microservices." A future feature can be added as a worker, tool adapter, model adapter, policy, memory provider, eval pack, or core module migration.

## Capability Manifest

Every extension must register through a manifest.

```toml
[capability]
id = "memory.reranker.local"
kind = "worker"
version = "0.1.0"
risk_level = "medium"
entrypoint = "workers/memory_reranker/main.py"

[permissions]
filesystem = ["state/memory/**"]
network = false
shell = false
models = ["ollama", "deepseek"]

[contracts]
input_schema = "schemas/memory_rerank_input.json"
output_schema = "schemas/memory_rerank_output.json"

[health]
command = "pytest tests/memory_reranker"
timeout_seconds = 120

[rollback]
strategy = "disable_capability_flag"
```

The runtime uses this manifest to decide how to start the capability, what it can access, how to test it, how to monitor it, and how to disable it.

## Core Contracts

The system should maintain a small set of stable interfaces:

- Task contract: how work is requested, claimed, updated, and completed.
- Message contract: how agents communicate through the message bus.
- Tool contract: how tools are invoked and permission-checked.
- Model contract: how model requests are routed and logged.
- Proposal contract: how upgrades are described and reviewed.
- Evaluation contract: how tests and benchmarks report evidence.
- Capability contract: how extensions declare identity, permissions, health checks, and rollback.
- Migration contract: how state schema changes are applied and reversed.

Contracts are versioned. Breaking changes require migration plans and user approval.

## Self-Evolution Loop

```text
Observe runtime behavior
  ↓
Detect capability gap
  ↓
Research external and internal solutions
  ↓
Create structured proposal
  ↓
Risk-score proposal
  ↓
Create isolated experiment
  ↓
Implement candidate change
  ↓
Run tests, evals, benchmarks, and safety checks
  ↓
Review results
  ↓
Approve automatically or request user approval
  ↓
Apply with feature flag or version switch
  ↓
Monitor health
  ↓
Rollback on failure
  ↓
Write lessons into memory
```

The runtime may improve any part of itself, including Rust core modules and system architecture. Higher-risk changes require stronger tests and explicit approval.

## Evolution Triggers

The MVP supports three research modes:

1. Task-driven research, enabled by default.
   - Triggered by task failure, low confidence, high token cost, repeated user intervention, slow execution, or missing capability.

2. Continuous background research, manually enabled.
   - Runs during idle time and searches for useful models, tools, frameworks, papers, repositories, and agent architecture patterns.

3. Scheduled research, manually enabled.
   - Runs daily or weekly and produces a capability audit and technology radar.

All modes produce structured findings and proposals. None can directly modify the active runtime.

## Proposal Format

```yaml
id: evo-2026-001
title: Add local reranker for memory search
target_area: memory_agent
risk_level: medium
problem:
  evidence:
    - memory_search_success_rate: 61%
    - repeated_failures: 12
proposal:
  change_type: new_worker_capability
  files_allowed:
    - workers/memory_agent/
    - tests/memory/
expected_benefit:
  success_rate_delta: "+15%"
  token_cost_delta: "-20%"
validation:
  tests:
    - memory_search_regression
    - retrieval_quality_benchmark
rollback:
  strategy: disable_capability_flag
requires_user_approval: false
```

Every evolution starts as a proposal. Code changes without a proposal are rejected by policy.

## Risk Levels

Level 1 changes can be automatically applied after tests pass:

- Prompts.
- Routing policy.
- New tests.
- New non-sensitive plugins.
- Non-sensitive worker behavior.
- Documentation and eval additions.

Level 2 changes require stronger validation and may require approval depending on policy:

- Agent strategies.
- Memory schema changes.
- Tool adapters.
- Model adapters.
- New external connectors.
- Capability registry changes.

Level 3 changes always require user approval:

- Rust core runtime.
- Recovery launcher.
- Policy engine.
- Permission expansion.
- New runtime dependencies.
- Architecture migration.
- Credential handling.
- Changes that transmit sensitive data.
- Changes that grant tools destructive abilities.

No level is permanently forbidden. Risk level only controls the proof and approval required.

## Experiment Isolation

The active runtime must not be modified directly. The Experiment Manager creates an isolated workspace for candidate changes.

```text
active runtime
  ↓
experiment worktree or copy
  ↓
coding agent edits experiment
  ↓
test agent validates experiment
  ↓
review agent audits patch
  ↓
release agent prepares application plan
```

Experiment output includes:

- Patch or branch.
- Proposal link.
- Test results.
- Benchmark results.
- Safety report.
- Migration notes.
- Rollback plan.
- Expected restart behavior.

## Evaluation System

Self-improvement is only valid when measured. The runtime maintains eval suites for each capability area.

Examples:

- Research quality: source reliability, novelty detection, duplicate filtering.
- Coding quality: test pass rate, patch minimality, boundary preservation.
- Review quality: bug detection, security detection, false positive rate.
- Model routing: accuracy, token cost, latency, fallback behavior.
- Memory: retrieval hit rate, stale-memory detection, citation quality.
- User assistance: helpfulness score, interruption cost, accepted suggestions.
- Runtime health: crash rate, restart success, queue latency, worker failure rate.

Changes without relevant evals can be proposed and tested manually, but they cannot be automatically applied.

## Upgrade and Restart Design

Core upgrades require an external restart path. The running core must not be responsible for resurrecting itself after it exits.

The runtime uses a two-layer boot model:

```text
Recovery Launcher
  ↓
Active Runtime Version
  ↓
Workers and Capabilities
```

The Recovery Launcher is a minimal supervisor binary or service wrapper. Its responsibilities are:

- Start the selected runtime version.
- Monitor the active runtime process.
- Detect clean exit, crash, failed health check, or failed upgrade.
- Restart the runtime after approved core upgrades.
- Switch the active version pointer.
- Roll back to the last healthy version.
- Pause workers during upgrade.
- Preserve logs and event store.

On macOS, this can integrate with `launchd`. On Linux, it can integrate with `systemd`. The MVP can also ship a simple foreground supervisor for development.

Core upgrade flow:

```text
1. Build candidate core in experiment directory.
2. Run unit, integration, and migration tests.
3. Run compatibility tests against current state.
4. Produce upgrade manifest.
5. Ask user for approval.
6. Recovery Launcher marks target version as pending.
7. Runtime drains or pauses workers.
8. Runtime exits with upgrade intent.
9. Recovery Launcher starts candidate version.
10. Candidate runs startup health checks.
11. If healthy, candidate becomes active.
12. If unhealthy, Recovery Launcher restores previous version.
```

The upgrade manifest records:

```toml
[upgrade]
from_version = "0.1.0"
to_version = "0.2.0"
risk_level = "high"
requires_user_approval = true
binary_path = "releases/0.2.0/agent-runtime"
rollback_version = "0.1.0"

[checks]
startup_health = true
state_migration = true
worker_compatibility = true
policy_compatibility = true
```

The Recovery Launcher can also evolve, but its upgrade policy is the strictest:

- Build a new launcher separately.
- Verify it can start the current runtime.
- Verify it can roll back from a deliberately failing runtime.
- Require explicit user approval.
- Keep the previous launcher until the new launcher proves healthy.

## User Context and Proactive Assistance

The User Context Engine builds a local situation model so the runtime can understand the user's current state and offer help.

Default enabled signals:

- Runtime task logs.
- User conversations with the runtime.
- Current workspace file changes.
- CLI command results produced through the runtime.
- Agent success and failure records.

Manually enabled signals:

- Active window title.
- Screen understanding.
- Browser tabs or history.
- Clipboard.
- Calendar.
- Messages.

The system may be proactive, but it must not be invisible. Sensitive signals require explicit opt-in. External transmission of sensitive data requires confirmation.

## Proactive Assistance Policy

The runtime supports three outreach modes:

- Inbox or proposals, for low-interruption suggestions.
- Daily or weekly digest, for summarized opportunities.
- Immediate alert, for high-value or high-urgency opportunities.

Each suggestion receives scores:

- Helpfulness.
- Urgency.
- Confidence.
- Privacy risk.
- Interruption cost.

Policy decides the channel:

```text
low value or low urgency
  → inbox

medium value
  → digest

high value, high confidence, low privacy risk
  → immediate alert

high privacy risk
  → request permission first
```

## Model Gateway

The Model Gateway centralizes model access so workers do not embed provider-specific logic.

MVP providers:

- OpenAI-compatible APIs.
- DeepSeek.
- Ollama.

Reserved providers:

- Anthropic.
- Gemini.
- Other local or cloud providers.

Example provider config:

```toml
[models.providers.deepseek]
kind = "openai_compatible"
base_url = "https://api.deepseek.com"
api_key_env = "DEEPSEEK_API_KEY"
default_model = "deepseek-chat"
```

The gateway logs:

- Provider.
- Model.
- Task type.
- Token cost.
- Latency.
- Failure reason.
- Quality feedback when available.

This lets the runtime learn which model is best for each task.

## Tool Gateway

The Tool Gateway is the only path to tools with side effects.

Tools may include:

- Shell commands.
- Filesystem access.
- Git.
- Web search.
- Browser automation.
- MCP tools.
- Computer Use.
- Local model servers.
- Future app connectors.

Each tool call is permission-checked, logged, and attached to a task or proposal. Tools cannot be invoked directly by arbitrary workers.

## Message Bus

Agents communicate through the core message bus. They do not directly call each other or share hidden state.

Message properties:

- ID.
- Sender.
- Recipient or topic.
- Task ID.
- Payload schema version.
- Priority.
- Created timestamp.
- Deadline.
- Required permissions.

The MVP can implement the message bus on SQLite queues. It can later migrate to a local broker if needed.

## State and Audit

The SQLite store records:

- Tasks.
- Messages.
- Events.
- Proposals.
- Experiments.
- Model calls.
- Tool calls.
- Capability registry entries.
- User context summaries.
- Approvals and rejections.
- Upgrade attempts.
- Health metrics.

An append-only JSONL audit log mirrors critical events for recovery and inspection.

## Directory Layout

```text
agent-runtime/
  core/
    orchestrator/
    supervisor/
    message_bus/
    model_gateway/
    tool_gateway/
    policy/
    capability_registry/
    evolution/
    experiments/
    user_context/
    proactive_assistance/
    upgrade/
    recovery/

  workers/
    research_agent/
    architect_agent/
    coding_agent/
    review_agent/
    test_agent/
    release_agent/
    memory_agent/
    security_agent/
    watchdog_agent/

  capabilities/
    installed/
    candidates/
    registry.toml

  schemas/
    tasks/
    messages/
    proposals/
    capabilities/
    evals/

  evals/
    benchmarks/
    regression/
    safety/
    user_assistance/

  proposals/
    pending/
    approved/
    rejected/
    applied/

  experiments/
    worktrees/
    reports/

  releases/
    active
    versions/

  state/
    runtime.sqlite
    event-log.jsonl
    snapshots/

  configs/
    models.toml
    policy.toml
    research.toml
    proactive_assistance.toml
```

## CLI Surface

Initial CLI commands:

```text
agentctl start
agentctl stop
agentctl status
agentctl logs

agentctl proposals list
agentctl proposals show <id>
agentctl approve <id>
agentctl reject <id>

agentctl experiments list
agentctl experiments show <id>

agentctl mode research task-driven
agentctl mode research continuous
agentctl mode research scheduled

agentctl capabilities list
agentctl capabilities enable <id>
agentctl capabilities disable <id>

agentctl context signals list
agentctl context signals enable <signal>
agentctl context signals disable <signal>

agentctl upgrade status
agentctl rollback
```

## MVP Implementation Order

1. Rust core skeleton with config loading, logging, and SQLite store.
2. Message bus and task queue.
3. Agent supervisor for Python workers.
4. Model Gateway with OpenAI-compatible, DeepSeek, and Ollama.
5. Tool Gateway with minimal filesystem, shell, and git permissions.
6. Proposal system and risk policy.
7. Experiment Manager using isolated worktrees or copied workspaces.
8. Test and Review workers.
9. Evolution Manager with task-driven shortfall detection.
10. Recovery Launcher and restartable core upgrade flow.
11. User Context Engine with default low-risk signals.
12. Proactive Assistance Engine with inbox, digest, and immediate alert policies.
13. Capability Registry and manifest-based extensions.
14. First end-to-end self-improvement flow.

## Non-Goals for MVP

- Web UI.
- Windows-first behavior.
- Hidden monitoring.
- Unapproved external transmission of sensitive data.
- Direct mutation of active runtime source.
- Fully autonomous high-risk core upgrades.
- Broad app integrations before the core evolution loop works.

## Success Criteria

The MVP is successful when it can:

1. Run continuously on a local Mac.
2. Start and supervise multiple Python agents.
3. Record tasks, model calls, tool calls, and outcomes.
4. Detect a simple capability gap from failed or inefficient work.
5. Generate a structured proposal.
6. Implement a candidate improvement in isolation.
7. Run tests and produce a review report.
8. Apply a low-risk change automatically.
9. Require approval for a high-risk change.
10. Upgrade and restart the Rust core through the Recovery Launcher.
11. Roll back when a candidate version fails health checks.
12. Produce proactive help suggestions through policy-controlled channels.
13. Add a new capability through a manifest without changing unrelated core modules.

## MVP Architecture Decisions

1. Rust async runtime: use Tokio.
2. Initial supervisor: begin with a foreground development Recovery Launcher, then add `launchd` and `systemd` integration after the upgrade flow is proven.
3. First eval proof target: code modification safety, because self-evolution depends on controlled patches, tests, review, and rollback.
4. Shell execution policy: disabled by default until the Tool Gateway permission model exists. Early shell access must use explicit allowlists tied to tests, git inspection, and build commands.
