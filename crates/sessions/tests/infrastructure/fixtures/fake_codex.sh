#!/bin/sh
# Fake `codex`. A new session (no arguments) first writes its rollout file as Codex does, under
# `codex-sessions/YYYY/MM/DD/` next to this link: one `session_meta` line with its id, its cwd and
# its start time. Then it prints its pid and arguments and keeps running until it is killed.
if [ $# -eq 0 ]; then
  dir="$(dirname "$0")/codex-sessions/$(date -u +%Y/%m/%d)"
  mkdir -p "$dir"
  id="0199a213-81c0-7800-8aa1-$(printf '%012d' $$)"
  started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"timestamp":"%s","type":"session_meta","payload":{"id":"%s","timestamp":"%s","cwd":"%s","originator":"codex_cli_rs"}}\n' \
    "$started" "$id" "$started" "$(pwd)" > "$dir/rollout-$id.jsonl"
fi
echo "pid=$$ args=$*"
exec /bin/sleep 300
