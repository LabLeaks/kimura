#!/usr/bin/env python3
# @module KIMURA.QUALITY.CODEX_TRANSPORT_PROXY
# Narrow allowlisted CONNECT proxy for Codex/OpenAI transport experiments.
# @fileimplements KIMURA.QUALITY.CODEX_TRANSPORT_PROXY
from __future__ import annotations

import argparse
import json
import selectors
import socket
import socketserver
import threading
import time
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Iterable


@dataclass(frozen=True)
class ProxyConfig:
    allow_hosts: frozenset[str]
    log_path: Path
    connect_timeout_seconds: float = 10.0


class AuditLogger:
    def __init__(self, path: Path) -> None:
        self._path = path
        self._lock = threading.Lock()

    def log(self, payload: dict[str, object]) -> None:
        record = dict(payload)
        record.setdefault("timestamp", time.time())
        line = json.dumps(record, sort_keys=True)
        with self._lock:
            self._path.parent.mkdir(parents=True, exist_ok=True)
            with self._path.open("a", encoding="utf-8") as handle:
                handle.write(line)
                handle.write("\n")


class ThreadedProxyServer(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True

    def __init__(
        self,
        server_address: tuple[str, int],
        request_handler_class: type[BaseHTTPRequestHandler],
        config: ProxyConfig,
    ) -> None:
        super().__init__(server_address, request_handler_class)
        self.proxy_config = config
        self.audit_logger = AuditLogger(config.log_path)


class ConnectProxyHandler(BaseHTTPRequestHandler):
    server: ThreadedProxyServer
    protocol_version = "HTTP/1.1"

    def log_message(self, format: str, *args: object) -> None:
        return

    def do_CONNECT(self) -> None:
        host, port = parse_connect_target(self.path)
        if host is None or port is None:
            self.send_error(400, "invalid CONNECT target")
            return

        allowed = host_allowed(self.server.proxy_config, host)
        self.server.audit_logger.log(
            {
                "event": "connect_request",
                "client": self.client_address[0],
                "host": host,
                "port": port,
                "allowed": allowed,
            }
        )
        if not allowed:
            self.send_error(403, "host not allowlisted")
            return

        upstream: socket.socket | None = None
        bytes_client_to_upstream = 0
        bytes_upstream_to_client = 0
        try:
            upstream = socket.create_connection(
                (host, port), timeout=self.server.proxy_config.connect_timeout_seconds
            )
            upstream.setblocking(False)
            self.connection.setblocking(False)
            self.send_response(200, "Connection Established")
            self.end_headers()
            bytes_client_to_upstream, bytes_upstream_to_client = tunnel_bidirectional(
                self.connection, upstream
            )
        except TimeoutError:
            self.server.audit_logger.log(
                {
                    "event": "connect_failed",
                    "client": self.client_address[0],
                    "host": host,
                    "port": port,
                    "reason": "timeout",
                }
            )
            self.send_error(504, "upstream connect timed out")
        except (ConnectionAbortedError, BrokenPipeError, OSError):
            self.server.audit_logger.log(
                {
                    "event": "connect_failed",
                    "client": self.client_address[0],
                    "host": host,
                    "port": port,
                    "reason": "connect_error",
                }
            )
            self.send_error(502, "upstream connect failed")
        finally:
            if upstream is not None:
                upstream.close()
                self.server.audit_logger.log(
                    {
                        "event": "connect_closed",
                        "client": self.client_address[0],
                        "host": host,
                        "port": port,
                        "bytes_client_to_upstream": bytes_client_to_upstream,
                        "bytes_upstream_to_client": bytes_upstream_to_client,
                    }
                )

    def do_GET(self) -> None:
        self.send_error(405, "CONNECT only")

    def do_POST(self) -> None:
        self.send_error(405, "CONNECT only")

def parse_connect_target(path: str) -> tuple[str | None, int | None]:
    if ":" not in path:
        return None, None
    host, port_text = path.rsplit(":", 1)
    if not host:
        return None, None
    try:
        port = int(port_text)
    except ValueError:
        return None, None
    if port < 1 or port > 65535:
        return None, None
    return host, port


def host_allowed(config: ProxyConfig, host: str) -> bool:
    return host in config.allow_hosts


def tunnel_bidirectional(
    client_socket: socket.socket,
    upstream_socket: socket.socket,
) -> tuple[int, int]:
    bytes_client_to_upstream = 0
    bytes_upstream_to_client = 0
    selector = selectors.DefaultSelector()
    streams = {
        "client": client_socket,
        "upstream": upstream_socket,
    }
    peer_names = {
        "client": "upstream",
        "upstream": "client",
    }
    pending_writes: dict[str, bytearray] = {
        "client": bytearray(),
        "upstream": bytearray(),
    }
    read_open = {"client", "upstream"}
    write_shutdown_pending: set[str] = set()

    selector.register(client_socket, selectors.EVENT_READ, "client")
    selector.register(upstream_socket, selectors.EVENT_READ, "upstream")

    def update_interest(stream_name: str) -> None:
        stream = streams[stream_name]
        events = 0
        if stream_name in read_open:
            events |= selectors.EVENT_READ
        if pending_writes[stream_name]:
            events |= selectors.EVENT_WRITE
        if events == 0:
            try:
                selector.unregister(stream)
            except (KeyError, ValueError, OSError):
                return
            return
        try:
            selector.modify(stream, events, stream_name)
        except KeyError:
            selector.register(stream, events, stream_name)

    def close_stream(stream_name: str) -> None:
        read_open.discard(stream_name)
        write_shutdown_pending.discard(stream_name)
        pending_writes[stream_name].clear()
        source = streams[stream_name]
        try:
            selector.unregister(source)
        except (KeyError, ValueError, OSError):
            pass

    def shutdown_peer_write(stream_name: str) -> None:
        peer = streams[stream_name]
        try:
            peer.shutdown(socket.SHUT_WR)
        except OSError:
            pass
        write_shutdown_pending.discard(stream_name)

    try:
        while read_open or pending_writes["client"] or pending_writes["upstream"]:
            events = selector.select(timeout=0.25)
            if not events:
                if client_socket.fileno() < 0:
                    close_stream("client")
                if upstream_socket.fileno() < 0:
                    close_stream("upstream")
                for stream_name in list(write_shutdown_pending):
                    if not pending_writes[stream_name]:
                        shutdown_peer_write(stream_name)
                continue
            for key, mask in events:
                stream_name = key.data
                source = streams[stream_name]
                peer_name = peer_names[stream_name]
                if mask & selectors.EVENT_READ:
                    try:
                        chunk = source.recv(65536)
                    except BlockingIOError:
                        chunk = None
                    except OSError:
                        close_stream(stream_name)
                        close_stream(peer_name)
                        continue
                    if chunk == b"":
                        read_open.discard(stream_name)
                        update_interest(stream_name)
                        if pending_writes[peer_name]:
                            write_shutdown_pending.add(peer_name)
                        else:
                            shutdown_peer_write(peer_name)
                        continue
                    if chunk:
                        pending_writes[peer_name].extend(chunk)
                        update_interest(peer_name)
                if mask & selectors.EVENT_WRITE:
                    buffer = pending_writes[stream_name]
                    if not buffer:
                        update_interest(stream_name)
                        continue
                    try:
                        sent = source.send(buffer)
                    except BlockingIOError:
                        continue
                    except OSError:
                        close_stream(stream_name)
                        close_stream(peer_name)
                        continue
                    if sent == 0:
                        close_stream(stream_name)
                        close_stream(peer_name)
                        continue
                    del buffer[:sent]
                    if stream_name == "upstream":
                        bytes_client_to_upstream += sent
                    else:
                        bytes_upstream_to_client += sent
                    update_interest(stream_name)
                    if not buffer and stream_name in write_shutdown_pending:
                        shutdown_peer_write(stream_name)
    finally:
        selector.close()
    return bytes_client_to_upstream, bytes_upstream_to_client


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Run an allowlisted CONNECT proxy for Codex/OpenAI transport experiments."
    )
    parser.add_argument("--bind-host", default="127.0.0.1")
    parser.add_argument("--bind-port", type=int, default=8787)
    parser.add_argument(
        "--allow-host",
        action="append",
        required=True,
        help="Allowlisted upstream hostname. May be repeated.",
    )
    parser.add_argument("--log-path", required=True)
    return parser.parse_args()


def make_server(
    *,
    bind_host: str,
    bind_port: int,
    allow_hosts: Iterable[str],
    log_path: Path,
) -> ThreadedProxyServer:
    config = ProxyConfig(
        allow_hosts=frozenset(host.strip() for host in allow_hosts if host.strip()),
        log_path=log_path,
    )
    return ThreadedProxyServer((bind_host, bind_port), ConnectProxyHandler, config)


def main() -> int:
    args = parse_args()
    with make_server(
        bind_host=args.bind_host,
        bind_port=args.bind_port,
        allow_hosts=args.allow_host,
        log_path=Path(args.log_path).resolve(),
    ) as server:
        print(f"proxy_listen={server.server_address[0]}:{server.server_address[1]}")
        server.serve_forever()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
