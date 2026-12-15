#!/bin/sh
# Fake `gh` (never the real GitHub): every branch has the open pull request #42, its checks passed.
case "$1 $2" in
  "pr list")
    echo '[{"number":42,"title":"Add login","url":"https://github.com/acme/app/pull/42","state":"OPEN","isDraft":false,"headRefName":"login","baseRefName":"main","statusCheckRollup":[],"reviewDecision":"APPROVED","mergeable":"MERGEABLE"}]'
    ;;
  *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
