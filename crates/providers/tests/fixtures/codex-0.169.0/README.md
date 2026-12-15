# Codex `notify` payloads (codex-cli 0.169.0)

Codex runs the `notify` program with the JSON appended as its **last argument** (not on stdin).
`agent-turn-complete` is the only type Codex sends. Field names confirmed in the 0.169.0 binary
(`hooks/src/legacy_notify.rs`: `agent-turn-complete`, `thread-id`, `turn-id`, `cwd`,
`input-messages`, `last-assistant-message`); the payload shape follows Codex's `docs/config.md`.

Not recorded from a real run (the real CLI is never run by the tests): values are synthetic.
