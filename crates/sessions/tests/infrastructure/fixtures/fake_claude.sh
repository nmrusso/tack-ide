#!/bin/sh
# Fake `claude`: prints where it runs, its arguments and its session env, then exits with 7.
echo "cwd=$(pwd)"
echo "args=$*"
echo "tack=$TACK_SESSION_ID"
exit 7
