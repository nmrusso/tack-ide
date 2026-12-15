#!/bin/sh
# Stand-in app for the relaunch tests: records the arguments it was started with in `args.txt`
# next to the link that ran it.
printf '%s\n' "$@" > "${0%/*}/args.txt"
