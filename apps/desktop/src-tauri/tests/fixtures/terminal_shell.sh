#!/bin/sh
# Fake login shell that wants to own its terminal, as an interactive bash does: in the session
# of whoever started it, it is a background job there and stops itself until it is brought to
# the front. It only goes on leading a session of its own, with no terminal to find.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
stat=$(cat "/proc/$$/stat")
# After the name: state, parent, group, session, terminal.
set -- "$4" ${stat##*) }
[ "$5" = "$$" ] && [ "$6" = "0" ] || kill -STOP $$
# A start-up file that asks something.
read -r answer </dev/tty
read -r answer
export TACK_FAKE_LOGIN="yes"
exec /bin/sh -c "$1"
