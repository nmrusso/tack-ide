#!/bin/sh
# Fake login shell whose start-up files leave a process holding the shell's output open (a
# daemon that keeps the inherited stdout), then run the script. The process records its pid
# next to the link that ran the shell, so the test can check it was killed.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
export TACK_FAKE_LOGIN="yes"
/bin/sleep 30 &
echo $! > "${0%/*}/sleep.pid"
exec /bin/sh -c "$4"
