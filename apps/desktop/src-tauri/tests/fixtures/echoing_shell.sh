#!/bin/sh
# Fake login shell that prints what it runs: the whole script first, then a terminal title
# before each command (a bash `DEBUG` trap), even between the marker and the environment. Its
# logout file fails.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
script="$4"
echo "running: $script"
env() {
    printf '\033]0;env -0\007'
    /usr/bin/env -i "$@" TACK_FAKE_LOGIN=yes TACK_SECOND=two
}
eval "$script"
exit 1
