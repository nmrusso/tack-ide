#!/bin/sh
# Fake CLI whose `--version` reports the PATH it runs with (a node script under nvm needs the
# login PATH to find `node`).
echo "path=$PATH"
