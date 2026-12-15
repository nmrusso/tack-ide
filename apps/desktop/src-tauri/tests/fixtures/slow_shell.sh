#!/bin/sh
# Fake login shell with slow start-up files.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
sleep 0.7
export TACK_FAKE_LOGIN="yes"
exec /bin/sh -c "$4"
