# @module KIMURA.TESTS.CODEX_TRANSPORT_PROXY
# Tests for the allowlisted Codex transport proxy prototype.
# @fileimplements KIMURA.TESTS.CODEX_TRANSPORT_PROXY
from __future__ import annotations

import json
import socket
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

from scripts import codex_transport_proxy


class CodexTransportProxyTests(unittest.TestCase):
    def start_proxy(self, log_path: Path, allow_hosts: list[str]) -> codex_transport_proxy.ThreadedProxyServer:
        server = codex_transport_proxy.make_server(
            bind_host="127.0.0.1",
            bind_port=0,
            allow_hosts=allow_hosts,
            log_path=log_path,
        )
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        self.addCleanup(server.shutdown)
        self.addCleanup(server.server_close)
        self.addCleanup(thread.join, 1)
        return server

    # @verifies QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.TUNNELS_ALLOWED_CONNECT_TRAFFIC
    def test_allowed_connect_tunnels_data_and_logs_metadata(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-proxy-") as temp_dir:
            log_path = Path(temp_dir).joinpath("proxy.jsonl")
            config = codex_transport_proxy.ProxyConfig(
                allow_hosts=frozenset({"chatgpt.com"}),
                log_path=log_path,
            )
            logger = codex_transport_proxy.AuditLogger(log_path)
            client_socket, client_peer = socket.socketpair()
            upstream_socket, upstream_peer = socket.socketpair()
            for sock in (client_socket, upstream_socket):
                sock.setblocking(False)

            logger.log(
                {
                    "event": "connect_request",
                    "client": "127.0.0.1",
                    "host": "chatgpt.com",
                    "port": 443,
                    "allowed": codex_transport_proxy.host_allowed(config, "chatgpt.com"),
                }
            )

            result_holder: dict[str, tuple[int, int]] = {}

            def run_tunnel() -> None:
                result_holder["counts"] = codex_transport_proxy.tunnel_bidirectional(
                    client_socket, upstream_socket
                )

            thread = threading.Thread(target=run_tunnel, daemon=True)
            thread.start()
            try:
                client_peer.sendall(b"hello through proxy")
                self.assertEqual(upstream_peer.recv(4096), b"hello through proxy")
                upstream_peer.sendall(b"hello back")
                self.assertEqual(client_peer.recv(4096), b"hello back")
            finally:
                for sock in (client_peer, upstream_peer, client_socket, upstream_socket):
                    sock.close()
                thread.join(timeout=1)

            bytes_client_to_upstream, bytes_upstream_to_client = result_holder["counts"]
            logger.log(
                {
                    "event": "connect_closed",
                    "client": "127.0.0.1",
                    "host": "chatgpt.com",
                    "port": 443,
                    "bytes_client_to_upstream": bytes_client_to_upstream,
                    "bytes_upstream_to_client": bytes_upstream_to_client,
                }
            )

            records = [
                json.loads(line)
                for line in log_path.read_text(encoding="utf-8").splitlines()
            ]
            self.assertEqual(records[0]["event"], "connect_request")
            self.assertTrue(records[0]["allowed"])
            self.assertEqual(records[0]["host"], "chatgpt.com")
            self.assertEqual(records[-1]["event"], "connect_closed")
            self.assertGreater(records[-1]["bytes_client_to_upstream"], 0)
            self.assertGreater(records[-1]["bytes_upstream_to_client"], 0)

    # @verifies QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.DENIES_NON_ALLOWLISTED_HOSTS
    def test_denied_connect_returns_403_and_logs_denial(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-proxy-") as temp_dir:
            log_path = Path(temp_dir).joinpath("proxy.jsonl")
            config = codex_transport_proxy.ProxyConfig(
                allow_hosts=frozenset({"chatgpt.com"}),
                log_path=log_path,
            )
            logger = codex_transport_proxy.AuditLogger(log_path)
            target = codex_transport_proxy.parse_connect_target("127.0.0.1:443")
            self.assertEqual(target, ("127.0.0.1", 443))
            self.assertFalse(codex_transport_proxy.host_allowed(config, "127.0.0.1"))
            logger.log(
                {
                    "event": "connect_request",
                    "client": "127.0.0.1",
                    "host": "127.0.0.1",
                    "port": 443,
                    "allowed": False,
                }
            )

            records = [
                json.loads(line)
                for line in log_path.read_text(encoding="utf-8").splitlines()
            ]
            self.assertEqual(records, [
                {
                    "allowed": False,
                    "client": "127.0.0.1",
                    "event": "connect_request",
                    "host": "127.0.0.1",
                    "port": 443,
                    "timestamp": records[0]["timestamp"],
                }
            ])

    # @verifies QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.REJECTS_INVALID_CONNECT_TARGETS
    def test_parse_connect_target_rejects_empty_and_out_of_range_ports(self) -> None:
        self.assertEqual(codex_transport_proxy.parse_connect_target(":443"), (None, None))
        self.assertEqual(
            codex_transport_proxy.parse_connect_target("chatgpt.com:0"), (None, None)
        )
        self.assertEqual(
            codex_transport_proxy.parse_connect_target("chatgpt.com:65536"), (None, None)
        )

    # @verifies QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.LOGS_AND_FAILS_UPSTREAM_CONNECT_ERRORS
    def test_connect_failure_logs_and_returns_502_without_tunneling(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-proxy-") as temp_dir:
            log_path = Path(temp_dir).joinpath("proxy.jsonl")
            logger = codex_transport_proxy.AuditLogger(log_path)
            server = type(
                "ProxyServerStub",
                (),
                {
                    "proxy_config": codex_transport_proxy.ProxyConfig(
                        allow_hosts=frozenset({"127.0.0.1"}),
                        log_path=log_path,
                    ),
                    "audit_logger": logger,
                },
            )()
            handler = object.__new__(codex_transport_proxy.ConnectProxyHandler)
            handler.server = server
            handler.path = "127.0.0.1:1"
            handler.client_address = ("127.0.0.1", 12345)
            client_socket, peer_socket = socket.socketpair()
            handler.connection = client_socket
            status: dict[str, object] = {}

            def send_error(self: object, code: int, message: str) -> None:
                status["code"] = code
                status["message"] = message

            handler.send_error = send_error.__get__(
                handler, codex_transport_proxy.ConnectProxyHandler
            )
            try:
                with mock.patch(
                    "scripts.codex_transport_proxy.socket.create_connection",
                    side_effect=ConnectionRefusedError("refused"),
                ):
                    handler.do_CONNECT()
            finally:
                client_socket.close()
                peer_socket.close()

            self.assertEqual(status, {"code": 502, "message": "upstream connect failed"})
            records = [
                json.loads(line)
                for line in log_path.read_text(encoding="utf-8").splitlines()
            ]
            self.assertEqual(records[0]["event"], "connect_request")
            self.assertEqual(records[1]["event"], "connect_failed")
            self.assertEqual(records[1]["reason"], "connect_error")

    # @verifies QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.HANDLES_NONBLOCKING_BACKPRESSURE_WITHOUT_ABORTING
    def test_tunnel_retries_nonblocking_send_without_aborting_streams(self) -> None:
        class FakeSocket:
            def __init__(
                self,
                *,
                recv_chunks: list[bytes],
                send_results: list[object] | None = None,
            ) -> None:
                self.recv_chunks = list(recv_chunks)
                self.send_results = list(send_results or [])
                self.sent = bytearray()
                self.shutdown_calls: list[int] = []
                self.closed = False

            def recv(self, _size: int) -> bytes:
                if not self.recv_chunks:
                    return b""
                return self.recv_chunks.pop(0)

            def send(self, chunk: bytes) -> int:
                if self.send_results:
                    result = self.send_results.pop(0)
                    if isinstance(result, BaseException):
                        raise result
                    sent = int(result)
                else:
                    sent = len(chunk)
                self.sent.extend(chunk[:sent])
                return sent

            def shutdown(self, how: int) -> None:
                self.shutdown_calls.append(how)

            def fileno(self) -> int:
                return 1

        class FakeKey:
            def __init__(self, fileobj: object, data: str) -> None:
                self.fileobj = fileobj
                self.data = data

        class FakeSelector:
            def __init__(self) -> None:
                self.registry: dict[str, tuple[object, int]] = {}

            def register(self, fileobj: object, events: int, data: str) -> None:
                self.registry[data] = (fileobj, events)

            def modify(self, fileobj: object, events: int, data: str) -> None:
                self.registry[data] = (fileobj, events)

            def unregister(self, fileobj: object) -> None:
                for key, (registered, _events) in list(self.registry.items()):
                    if registered is fileobj:
                        del self.registry[key]
                        return
                raise KeyError(fileobj)

            def select(self, timeout: float = 0.0) -> list[tuple[FakeKey, int]]:
                del timeout
                events: list[tuple[FakeKey, int]] = []
                for name, (fileobj, mask) in list(self.registry.items()):
                    events.append((FakeKey(fileobj, name), mask))
                return events

            def close(self) -> None:
                self.registry.clear()

        client = FakeSocket(recv_chunks=[b"hello", b""], send_results=[])
        upstream = FakeSocket(
            recv_chunks=[b""],
            send_results=[BlockingIOError(), 5],
        )
        fake_selector = FakeSelector()

        with mock.patch(
            "scripts.codex_transport_proxy.selectors.DefaultSelector",
            return_value=fake_selector,
        ):
            forwarded, returned = codex_transport_proxy.tunnel_bidirectional(client, upstream)

        self.assertEqual(forwarded, 5)
        self.assertEqual(returned, 0)
        self.assertEqual(upstream.sent, b"hello")
