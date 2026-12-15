#!/bin/sh
# Stands in for git: records the lock setting it runs with next to the folder it runs in (the
# test repository's parent), then runs the real git.
echo "GIT_OPTIONAL_LOCKS=${GIT_OPTIONAL_LOCKS:-unset}" >> "$PWD/../git-calls.log"
exec git "$@"
