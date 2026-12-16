# Research loop · policy or another scheduler?

## Contract and cost lock

A result is acceptable only with an identified owner, evidence for the current premise and a completed check. An independent counterexample can change the premise even after acceptance. Wake the responsible role exactly once at a settled boundary, preserve evidence links through a restart, discard stale or duplicate receipts, and stop all dependent work on cancellation. Do not infer remote completion from local persistence. No access to provider credentials, tools or live model calls on a runner. Never install a plugin or daemon. This study costs one hosted prototype job (≤60 minutes plus normal CI), one fixed live pilot and a hosted observer, with repairs only on diagnosed failures. Stop on operator request, unavailable included capacity, or exhaustion. No indefinite heartbeats as a success metric.

### Prior art and choice of boundary

Inspected `0xPlaygrounds/rig` at `58a82efa76258529953c89b8b5d39342a3877c10`:

- `rig-agent/src/run/mod.rs`: `AgentRun` already represents conversational progress, individual turn limits and tool policy. A scientific obligation need not be a conversation.
- `rig-ecs/src/{lib,stage,inbox}.rs`: `AgentPlugin` runs `AgentPass` to quiescence and records effects. `Deliver` routes an authored message to an agent. `Inform` commits to the conversation without starting model inference; `Queue`/`Steer` may start it. A policy must not claim inference just because a message was emitted.
- `rig-ecs/src/{session_log,restore}.rs`: `Saved` reflected resources and conversations belong to a session store. Recreate the Bevy app over the same store, not the same live world. This tests clean restart at specified boundaries, not atomic external exactly-once delivery or arbitrary OS crashes.
- `rig-harness/src/lib.rs` hosts the kernel and launcher services; `plugins/rig-watch/src/lib.rs` already persists file watches with a finite wake budget. Native `task`, `message`, `wait` and `watch` are the ordinary control. They suffice for process completion but do not decide whether a result is stale relative to *another* premise.

Prototype the decision layer only, isolated from the Flexion workspace. Use actual Bevy systems, Rig inbox and restore; a deterministic hosted trace must inspect what reached the recipient. A CPU-only job cannot launch subscription workers. A laptop coordinator must relay validated events to native workers in either arm. Count this boundary as human-equivalent orchestration work; do not claim an installed autonomous service. A plugin costing more for the same outcome loses to the native control.

### Matched native pilot

Two independent invented tasks from a separate fixture author, one in morphology and one in logistics. Two fresh workers per task (plain versus event-directed), identical text, catalog model, tools (none), two calls each, one initial answer and one chance to revise after the same withheld evidence. Counterbalance arm order across tasks. No intervention to improve an answer. Keep the second brief back until the first decisions exist. Independent reviewers supply the evidence and judge blind to the worker identities. Report routing, actual calls, omitted obligations, false decisions, manual relays and recovery separately. Budget at most two simultaneous native workers, four inventors, two review briefs and two blinded grading briefs, each response ≤4 minutes; no paid retries. No worker writes repository files. Keep real agent text out of public artifacts.

The dataflow test must distinguish a prior green report arriving after a revision, repeated counterexample delivery, a cancelled or skipped check masquerading as evidence, ownership collision, and an old revision that never reported. Check immediate cancellation and no further dispatch, restart with open obligations, and fixed idle frames after resolution. No model invocation counted as saved on the basis of a simulated worker. Test a deliberately broken evaluator. Account for interruptions and startup overhead. No claim of statistical power from two tasks. Require strictly fewer missed obligations or fewer relays on both tasks, no false discoveries or duplicate dispatch, no lost evidence and no cost increase in model calls before advocating adoption. Otherwise retain native tools. A narrower reusable policy may still be worth documenting.
