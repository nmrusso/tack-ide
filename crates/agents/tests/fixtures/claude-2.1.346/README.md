# Subagent transcript fixture (claude 2.1.346)

`subagent_transcript.jsonl` is synthetic, built to match the shape of a real
`<projects>/<project>/<session>/subagents/agent-<id>.jsonl` written by `claude 2.1.346`
(line kinds `user`, `assistant`, `attachment`, `api-request`, `api-request-blob`; content blocks
`text`, `thinking`, `tool_use`, `tool_result` with string or block content and `is_error`).
Paths and ids are anonymized and match the hook fixtures in
`crates/providers/tests/fixtures/claude-2.1.346/`. The last two lines are deliberately
unknown (a future line kind, and a line that is not JSON).

`subagent_meta.json` is synthetic too, with the keys of the `agent-<id>.meta.json` files
`claude 2.1.346` writes next to each subagent transcript (`agentType`, `isBuiltIn`,
`description`, `toolUseId`, `spawnDepth`, `requestShape`, `requestNonInteractive`, `model`,
`modelNotNamed`, `pickedEffortModel`, `finished`); its `toolUseId` and `description` are the
`Agent` call of `pre_tool_use_agent.json`.
