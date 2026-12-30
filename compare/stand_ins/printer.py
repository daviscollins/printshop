"""A made-up printer: MQTT over TLS. It reports what it's told to, and notes everything it's sent."""

import itertools
import json
import socket
import ssl
import struct
import subprocess
import threading

from . import Notes

CONNECT, CONNACK, PUBLISH, SUBSCRIBE, SUBACK, PING, PONG = 0x10, 0x20, 0x30, 0x82, 0x90, 0xC0, 0xD0
WRONG_CODE = 5


def make_certificate(folder, name):
    """A certificate it made itself, as a printer has. -> the file with it and its key"""
    key, certificate, both = (folder / f"{name}.{ending}" for ending in ("key", "crt", "pem"))
    command = ["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes"]
    command += ["-days", "3650", "-subj", f"/CN={name}", "-keyout", str(key), "-out", str(certificate)]
    subprocess.run(command, check=True, capture_output=True)
    both.write_text(key.read_text() + certificate.read_text())
    return both


def packet(kind, body):
    size, length = len(body), b""
    while True:
        size, low = divmod(size, 128)
        length += bytes([low | (0x80 if size else 0)])
        if not size:
            return bytes([kind]) + length + body


def take(body, at):
    """A string in a packet. -> (it, where the next thing starts)"""
    length = struct.unpack_from("!H", body, at)[0]
    return body[at + 2 : at + 2 + length].decode(), at + 2 + length


class Printer:
    def __init__(self, address, port, certificate, code, status=None):
        """`status` is its answer when it's asked for everything. Without one it says nothing."""
        self.code, self.status, self.notes = code, status, Notes()
        self.context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        self.context.load_cert_chain(certificate)
        self.is_silent = False  # as when it's switched off, and nobody told the server
        self.lock, self.listening = threading.Lock(), {}  # {connection: the topic it wants}
        self.told = []  # connections that asked for everything, and were answered
        self.server = socket.create_server((address, port), reuse_port=False)
        self.port = self.server.getsockname()[1]
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        for number in itertools.count(1):
            try:
                plain, _ = self.server.accept()
            except OSError:
                return
            threading.Thread(target=self.serve, args=(plain, number), daemon=True).start()

    def serve(self, plain, number):
        connection = None
        try:
            connection = self.context.wrap_socket(plain, server_side=True)
            stream = connection.makefile("rb")
            while kind := stream.read(1):
                size, shift = 0, 0
                while True:
                    byte = stream.read(1)[0]
                    size |= (byte & 0x7F) << shift
                    shift += 7
                    if not byte & 0x80:
                        break
                self.answer(connection, number, kind[0], stream.read(size))
        except (OSError, IndexError):
            pass  # it went away
        finally:
            with self.lock:
                if self.listening.pop(connection, None):
                    self.notes.add({"left": True}, number)
            (connection or plain).close()

    def answer(self, connection, number, kind, body):
        if kind == CONNECT:
            _, at = take(body, 0)
            version, flags, keep_alive = struct.unpack_from("!BBH", body, at)
            client, at = take(body, at + 4)
            user, at = take(body, at)
            code, _ = take(body, at)
            about = {"version": version, "flags": flags, "keep_alive": keep_alive, "client": client, "user": user, "code": code}
            self.notes.add({"connect": about}, number)
            self.send(connection, CONNACK, bytes([0, 0 if code == self.code else WRONG_CODE]))
        elif kind == SUBSCRIBE:
            topic, at = take(body, 2)
            self.notes.add({"subscribe": topic, "quality": body[at]}, number)
            self.send(connection, SUBACK, body[:2] + b"\0")
            with self.lock:
                self.listening[connection] = topic
        elif kind & 0xF0 == PUBLISH:
            topic, at = take(body, 0)
            said = json.loads(body[at:])
            self.notes.add({"publish": topic, "says": said}, number)
            if said.get("pushing", {}).get("command") == "pushall" and self.status:
                self.say(self.status)
            self.told.append(connection)
        elif kind == PING:
            self.send(connection, PONG, b"")
        else:
            self.notes.add({"kind": kind, "body": body.hex()}, number)

    def is_followed(self):
        """Someone listens, and everyone who does was told everything."""
        with self.lock:
            return bool(self.listening) and all(connection in self.told for connection in self.listening)

    def send(self, connection, kind, body):
        if not self.is_silent:
            with self.lock:
                connection.sendall(packet(kind, body))

    def send_raw(self, raw):
        """Exactly these bytes, to everyone who listens."""
        with self.lock:
            for connection in self.listening:
                connection.sendall(raw)

    def say(self, report):
        """Tells everyone who listens."""
        with self.lock:
            listening = list(self.listening.items())
        for connection, topic in listening:
            name = topic.encode()
            body = struct.pack("!H", len(name)) + name + json.dumps({"print": report}).encode()
            try:
                self.send(connection, PUBLISH, body)
            except OSError:
                pass

    def hang_up(self):
        with self.lock:
            for connection in self.listening:
                try:
                    connection.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass  # it had just gone itself

    def close(self):
        try:
            self.server.shutdown(socket.SHUT_RDWR)  # or it would still take one more connection
        except OSError:
            pass
        self.server.close()
        self.hang_up()
