#!/bin/sh
# Stands in for git: the user's own config is `user.gitconfig`, next to the folder it runs in
# (the test repository's parent).
export GIT_CONFIG_GLOBAL="$PWD/../user.gitconfig" GIT_CONFIG_NOSYSTEM=1
exec git "$@"
