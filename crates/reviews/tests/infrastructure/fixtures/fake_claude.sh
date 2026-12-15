#!/bin/sh
# Fake `claude` that reads its input as a TUI does (raw mode, no echo) and prints every byte it
# gets visibly (`cat -v`: ESC as `^[`, CR as `^M`), once it says it is ready.
stty raw -echo
echo "ready"
exec cat -v
