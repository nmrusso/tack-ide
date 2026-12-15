#!/bin/sh
# Fake login shell: run as `<shell> -l -i -c <script>`, it prints start-up noise (like a motd or
# an rc file's echo), adds to PATH as a profile would, then runs the script.
[ "$1" = "-l" ] && [ "$2" = "-i" ] && [ "$3" = "-c" ] || exit 9
echo "Welcome to the fake shell"
export PATH="/opt/fake-login/bin:$PATH"
export TACK_FAKE_LOGIN="yes"
export TACK_MULTILINE="first
second"
exec /bin/sh -c "$4"
