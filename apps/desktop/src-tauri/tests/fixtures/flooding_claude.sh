#!/bin/sh
# Fake `claude` that prints numbered lines faster than any page reads, then waits until it is
# killed.
echo "flood starts"
# Whole numbers in every `seq`: BSD's (macOS) prints a million as `1e+06` by default.
seq -f %.0f 1 2000000
echo "flood ends"
exec /bin/sleep 300
