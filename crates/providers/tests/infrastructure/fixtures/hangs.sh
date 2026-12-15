#!/bin/sh
# A `--version` that never answers. Its child records its pid next to the link that ran it,
# so the test can check the whole process group was killed. Absolute `sleep`: the probe's PATH
# is only the test's bin dir.
/bin/sleep 30 &
echo $! > "${0%/*}/sleep.pid"
wait
