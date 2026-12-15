#!/bin/sh
# Fake login shell whose start-up never ends. Its child records its pid next to the link that
# ran it, so the test can check it was killed.
/bin/sleep 30 &
echo $! > "${0%/*}/sleep.pid"
wait
