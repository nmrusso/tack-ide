#!/bin/sh
# Fake `claude`: prints its arguments, then waits until it is killed.
echo "args=$*"
exec /bin/sleep 300
