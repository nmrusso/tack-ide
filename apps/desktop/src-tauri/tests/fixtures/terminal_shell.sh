#!/bin/sh
# Fake login shell that wants to own its terminal, as an interactive bash does: in the session
# of whoever started it, it is a background job there and stops itself until it is brought to
# the front. It only goes on leading a session of its own, with no terminal to find.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
script=$4
# Its group, its terminal (`?`, or `??` on macOS: none) and its state (`s`: a session leader).
set -- $(ps -o pgid= -o tty= -o stat= -p $$)
case "$2:$3" in
  "?:"*s* | "??:"*s*) [ "$1" = "$$" ] || kill -STOP $$ ;;
  *) kill -STOP $$ ;;
esac
# A start-up file that asks something.
read -r answer </dev/tty
read -r answer
export TACK_FAKE_LOGIN="yes"
exec /bin/sh -c "$script"
