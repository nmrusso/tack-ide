#!/bin/sh
# Fake `claude` that prints numbered lines faster than any page reads, then waits until it is
# killed.
echo "flood starts"
seq 1 2000000
echo "flood ends"
exec /bin/sleep 300
