#!/usr/bin/env python3
"""№1040 (ZG-9) test server: the chunked streaming POST on port 18840.

Routes:
  POST /stream  — the body echoed back in 3 chunks (64 KiB each, flushed
                  with a small delay so the pull protocol actually pulls);
  POST /slow    — the body echoed after a 4 s delay (the timeout_ms test);
  POST /big     — 256 KiB (the max_bytes budget test).
"""
import http.server
import socketserver
import sys
import time

PORT = 18840
CHUNK = 64 * 1024


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(length) if length else b""
        if self.path == "/slow":
            time.sleep(4.0)
            payload = body
        elif self.path == "/big":
            payload = body * 8  # 256 KiB
        else:  # /stream
            payload = body * 3  # ~192 KiB in 3 flushes
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        # the chunked delivery: the 64 KiB blocks with the flushes
        for i in range(0, len(payload), CHUNK):
            self.wfile.write(payload[i:i + CHUNK])
            self.wfile.flush()
            time.sleep(0.05)

    def log_message(self, *a):
        pass


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True


if __name__ == "__main__":
    with Server(("127.0.0.1", PORT), Handler) as httpd:
        print("ready", flush=True)
        httpd.serve_forever()
