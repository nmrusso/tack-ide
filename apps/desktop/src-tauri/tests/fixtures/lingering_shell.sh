#!/bin/sh
# Fake login shell that prints its environment, then never ends (a logout file that waits). Its
# child records its pid next to the link that ran the shell.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
export TACK_FAKE_LOGIN="yes"
/bin/sh -c "$4"
/bin/sleep 30 &
echo $! > "${0%/*}/sleep.pid"
wait
