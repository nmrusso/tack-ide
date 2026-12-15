#!/usr/bin/env python3
"""A tiny stdio language server for the Language module's tests (never a real one).

Speaks the LSP base protocol (Content-Length framing) and answers:
  initialize       -> capabilities {hoverProvider: true}
  shutdown         -> null
  exit             -> exits 0 (unless --stubborn)
  test/info        -> {pid, cwd, args, marker ($TACK_LSP_MARKER), home ($HOME)}
  test/echo        -> notification test/echoed with the same params
  test/burst       -> three notifications: two in one write, one split across writes
                      with a Content-Type header
  test/flood       -> params.count notifications test/flooded {n, padding}, params.size
                      bytes each, as fast as they are read
  test/spawnChild  -> starts `sleep 300` and answers {pid}
  test/crash       -> exits 3 at once
With --stubborn it ignores SIGTERM/SIGHUP, `exit` and the end of its input.
Every method received is appended to methods.log in its working directory, one per line.
"""
import json
import os
import signal
import subprocess
import sys
import time

STUBBORN = "--stubborn" in sys.argv
LOG = os.path.join(os.getcwd(), "methods.log")
OUT = sys.stdout.buffer
IN = sys.stdin.buffer


def log(line):
    with open(LOG, "a", encoding="utf-8") as handle:
        handle.write(line + "\n")


def frame(message, extra_header=b""):
    body = json.dumps(message, ensure_ascii=False).encode("utf-8")
    return b"Content-Length: %d\r\n%s\r\n" % (len(body), extra_header) + body


def send(message):
    OUT.write(frame(message))
    OUT.flush()


def read():
    length = None
    while True:
        line = IN.readline()
        if not line:
            return None
        line = line.strip()
        if not line:
            if length is None:
                continue
            break
        name, _, value = line.partition(b":")
        if name.strip().lower() == b"content-length":
            length = int(value.strip())
    return json.loads(IN.read(length).decode("utf-8"))


def burst():
    first = frame({"jsonrpc": "2.0", "method": "test/burst", "params": {"n": 1}})
    second = frame({"jsonrpc": "2.0", "method": "test/burst", "params": {"n": 2}})
    OUT.write(first + second)
    OUT.flush()
    third = frame(
        {"jsonrpc": "2.0", "method": "test/burst", "params": {"n": 3}},
        b"Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n",
    )
    OUT.write(third[:10])
    OUT.flush()
    time.sleep(0.05)
    OUT.write(third[10:])
    OUT.flush()


def main():
    if STUBBORN:
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        signal.signal(signal.SIGHUP, signal.SIG_IGN)
    sys.stderr.write("fake-lsp: started\n")
    sys.stderr.flush()
    while True:
        message = read()
        if message is None:
            log("eof")
            break
        method = message.get("method")
        log(method or "response")
        request_id = message.get("id")
        if method == "initialize":
            send({"jsonrpc": "2.0", "id": request_id,
                  "result": {"capabilities": {"hoverProvider": True},
                             "serverInfo": {"name": "fake-lsp"}}})
        elif method == "shutdown":
            send({"jsonrpc": "2.0", "id": request_id, "result": None})
        elif method == "exit":
            if not STUBBORN:
                sys.exit(0)
        elif method == "test/info":
            send({"jsonrpc": "2.0", "id": request_id,
                  "result": {"pid": os.getpid(), "cwd": os.getcwd(), "args": sys.argv[1:],
                             "marker": os.environ.get("TACK_LSP_MARKER"),
                             "home": os.environ.get("HOME")}})
        elif method == "test/echo":
            send({"jsonrpc": "2.0", "method": "test/echoed", "params": message.get("params")})
        elif method == "test/burst":
            burst()
        elif method == "test/flood":
            params = message["params"]
            padding = "x" * params["size"]
            for n in range(params["count"]):
                send({"jsonrpc": "2.0", "method": "test/flooded",
                      "params": {"n": n, "padding": padding}})
        elif method == "test/spawnChild":
            child = subprocess.Popen(["sleep", "300"])
            send({"jsonrpc": "2.0", "id": request_id, "result": {"pid": child.pid}})
        elif method == "test/crash":
            os._exit(3)
    while STUBBORN:
        time.sleep(1)


main()
