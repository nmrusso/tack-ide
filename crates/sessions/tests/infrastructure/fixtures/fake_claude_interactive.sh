#!/bin/sh
# Fake interactive `claude`: prints a banner, then waits for the user until it is killed.
echo "claude (fake) tack=$TACK_SESSION_ID"
exec /bin/sleep 300
