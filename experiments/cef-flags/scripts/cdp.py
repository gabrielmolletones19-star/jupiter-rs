#!/usr/bin/env python3
"""Cliente CDP mínimo (WebSocket stdlib) para el benchmark de flags CEF."""
import base64
import json
import os
import socket
import struct
import urllib.request


class WS:
    def __init__(self, url, timeout=15):
        assert url.startswith("ws://"), url
        hostport, path = url[5:].split("/", 1)
        path = "/" + path
        if ":" in hostport:
            host, port = hostport.rsplit(":", 1)
            port = int(port)
        else:
            host, port = hostport, 80
        self.sock = socket.create_connection((host, port), timeout=timeout)
        self.sock.settimeout(timeout)
        key = base64.b64encode(os.urandom(16)).decode()
        req = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {host}:{port}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(req.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise RuntimeError("handshake cerrado")
            buf += chunk
        head, rest = buf.split(b"\r\n\r\n", 1)
        if b" 101 " not in head.split(b"\r\n")[0]:
            raise RuntimeError("handshake fallido: " + head.decode(errors="replace"))
        self.buf = rest
        self.next_id = 0

    def _read_exact(self, n):
        while len(self.buf) < n:
            chunk = self.sock.recv(max(4096, n - len(self.buf)))
            if not chunk:
                raise RuntimeError("socket cerrado")
            self.buf += chunk
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def send(self, obj):
        data = json.dumps(obj).encode()
        header = bytearray([0x81])
        mask = os.urandom(4)
        n = len(data)
        if n < 126:
            header.append(0x80 | n)
        elif n < 65536:
            header.append(0x80 | 126)
            header += struct.pack(">H", n)
        else:
            header.append(0x80 | 127)
            header += struct.pack(">Q", n)
        header += mask
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(data))
        self.sock.sendall(bytes(header) + masked)

    def recv(self):
        while True:
            b0, b1 = self._read_exact(2)
            opcode = b0 & 0x0F
            length = b1 & 0x7F
            if length == 126:
                length = struct.unpack(">H", self._read_exact(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", self._read_exact(8))[0]
            masked = b1 & 0x80
            mask = self._read_exact(4) if masked else None
            payload = self._read_exact(length)
            if mask:
                payload = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
            if opcode == 0x9:  # ping -> pong
                header = bytearray([0x8A])
                if len(payload) < 126:
                    header.append(len(payload))
                else:
                    header.append(126)
                    header += struct.pack(">H", len(payload))
                self.sock.sendall(bytes(header) + payload)
                continue
            if opcode == 0x8:
                raise RuntimeError("close frame")
            if opcode in (0x1, 0x2):
                return json.loads(payload.decode())

    def call(self, method, params=None):
        self.next_id += 1
        mid = self.next_id
        self.send({"id": mid, "method": method, "params": params or {}})
        while True:
            msg = self.recv()
            if msg.get("id") == mid:
                if "error" in msg:
                    raise RuntimeError(f"CDP error: {msg['error']}")
                return msg.get("result", {})

    def close(self):
        try:
            self.sock.close()
        except OSError:
            pass


def targets(port, timeout=3.0):
    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=timeout) as r:
        return json.loads(r.read().decode())


def pages(port, timeout=3.0):
    return [t for t in targets(port, timeout=timeout) if t.get("type") == "page"]


def process_info(port, timeout=5.0):
    """Lista [{id, type, cpuTime}] de SystemInfo.getProcessInfo (browser CDP)."""
    try:
        with urllib.request.urlopen(
            f"http://127.0.0.1:{port}/json/version", timeout=timeout
        ) as r:
            ver = json.loads(r.read().decode())
        ws = WS(ver["webSocketDebuggerUrl"], timeout=timeout)
        try:
            res = ws.call("SystemInfo.getProcessInfo")
            return res.get("processInfo", [])
        finally:
            ws.close()
    except Exception:
        return []


def evaluate(ws_url, expression, timeout=15.0, user_gesture=False):
    ws = WS(ws_url, timeout=timeout)
    try:
        res = ws.call(
            "Runtime.evaluate",
            {
                "expression": expression,
                "returnByValue": True,
                "awaitPromise": True,
                "userGesture": bool(user_gesture),
            },
        )
        if "exceptionDetails" in res:
            desc = res["exceptionDetails"].get("exception", {}).get(
                "description", res["exceptionDetails"]
            )
            raise RuntimeError(f"JS exception: {desc}")
        return res.get("result", {}).get("value")
    finally:
        ws.close()
