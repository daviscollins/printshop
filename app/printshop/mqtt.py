"""Just enough MQTT 3.1.1 to log in to the printer, subscribe, and ask for a status report."""

import hashlib
import hmac
import json
import socket
import ssl
import struct

from .common import new_id
from .config import MQTT_PORT

# Packet types, in the high half of a packet's first byte
CONNECT, CONNACK, PUBLISH, SUBSCRIBE, PINGREQ = 0x10, 0x20, 0x30, 0x82, 0xC0
USERNAME_PASSWORD_CLEAN = 0xC2
KEEP_ALIVE = 60
LARGEST_PACKET = 4_000_000


class Refused(Exception):
    """A problem that retrying quickly will not fix."""


def string(value):
    encoded = value.encode()
    return struct.pack("!H", len(encoded)) + encoded


def packet_length(size):
    """MQTT's variable-length number: seven bits to a byte, with the top bit set on all but the last."""
    encoded = b""
    while True:
        size, low = divmod(size, 128)
        encoded += bytes([low | (0x80 if size else 0)])
        if not size:
            return encoded


def take_packet(buffer):
    """-> (kind, body, the rest) if the buffer starts with a whole packet, else None"""
    size = 0
    for i in range(1, 5):
        if len(buffer) <= i:
            return None
        size |= (buffer[i] & 0x7F) << (7 * (i - 1))
        if not buffer[i] & 0x80:
            break
    else:
        raise ConnectionError("Bad data from the printer")
    if size > LARGEST_PACKET:
        raise ConnectionError("Bad data from the printer")
    start = i + 1
    if len(buffer) < start + size:
        return None
    return buffer[0] & 0xF0, buffer[start : start + size], buffer[start + size :]


class PrinterConnection:
    def __init__(self, ip, serial, access_code, fingerprint=None, timeout=8):
        self.serial, self.buffer = serial, b""
        self.socket = self.open(ip, timeout)
        try:
            self.fingerprint = hashlib.sha256(self.socket.getpeercert(binary_form=True)).hexdigest()
            if fingerprint and not hmac.compare_digest(fingerprint, self.fingerprint):
                raise Refused(
                    f"The device at {ip} is not the printer that was connected before. "
                    "If the printer was replaced or reset, enter its access code again under Settings, Set up printer again."
                )
            self.log_in(access_code)
            self.send(SUBSCRIBE, b"\x00\x01" + string(f"device/{serial}/report") + b"\x00")
            self.request_status()
        except Exception:
            self.close()
            raise

    @staticmethod
    def open(ip, timeout):
        # The printer's certificate is self-issued, so there is no public authority to check it against.
        # Its fingerprint is saved on first connect instead, and checked before the access code is sent.
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
        context.check_hostname = False
        context.verify_mode = ssl.CERT_NONE
        plain = socket.create_connection((ip, MQTT_PORT), timeout=timeout)
        try:
            return context.wrap_socket(plain)
        except Exception:
            plain.close()
            raise

    def log_in(self, access_code):
        header = string("MQTT") + bytes([4, USERNAME_PASSWORD_CLEAN]) + struct.pack("!H", KEEP_ALIVE)
        self.send(CONNECT, header + string("printshop-" + new_id()) + string("bblp") + string(access_code))
        kind, body = self.next_packet()
        if kind != CONNACK or len(body) < 2:
            raise ConnectionError("Unexpected reply from the printer")
        if body[1]:
            raise Refused(
                "The printer rejected the access code. It changes if you refresh it on the printer's screen; "
                "enter the new one under Settings, Set up printer again."
            )

    def request_status(self):
        """The only message printshop ever sends: "tell me your full status"."""
        request = {"pushing": {"sequence_id": "0", "command": "pushall"}}
        self.send(PUBLISH, string(f"device/{self.serial}/request") + json.dumps(request).encode())

    def ping(self):
        self.send(PINGREQ, b"")

    def send(self, kind, body):
        self.socket.sendall(bytes([kind]) + packet_length(len(body)) + body)

    def next_packet(self):
        while True:
            packet = take_packet(self.buffer)
            if packet:
                kind, body, self.buffer = packet
                return kind, body
            received = self.socket.recv(65536)
            if not received:
                raise ConnectionError("The printer closed the connection")
            self.buffer += received

    def next_report(self):
        """The next status report, or None if something else came."""
        kind, body = self.next_packet()
        if kind != PUBLISH or len(body) < 2:
            return None
        topic_length = struct.unpack("!H", body[:2])[0]
        try:
            return json.loads(body[2 + topic_length :])
        except ValueError:
            return None

    def close(self):
        try:
            self.socket.close()
        except OSError:
            pass
