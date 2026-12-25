"""Gets the text out of an order: a screenshot, email, PDF, web page or plain text."""

import email
import email.policy
import email.utils
import re
import subprocess
from html.parser import HTMLParser

TIMEOUT = 60  # seconds


class Unreadable(ValueError):
    """Something the page can show as it is."""


class TextOnly(HTMLParser):
    """Keeps a web page's text, with a line break wherever a block starts or ends."""

    BLOCKS = {"p", "div", "tr", "td", "th", "li", "br", "table", "h1", "h2", "h3", "h4", "section", "ul"}
    HIDDEN = {"style", "script", "head", "title"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.pieces, self.hidden = [], 0

    def handle_starttag(self, tag, attrs):
        if tag in self.HIDDEN:
            self.hidden += 1
        elif tag in self.BLOCKS:
            self.pieces.append("\n")

    def handle_endtag(self, tag):
        if tag in self.HIDDEN:
            self.hidden = max(0, self.hidden - 1)
        elif tag in self.BLOCKS:
            self.pieces.append("\n")

    def handle_data(self, data):
        if not self.hidden:
            self.pieces.append(re.sub(r"\s+", " ", data))


def from_html(page):
    parser = TextOnly()
    parser.feed(page)
    parser.close()
    return "".join(parser.pieces)


def run(command, data, what):
    try:
        result = subprocess.run(command, input=data, capture_output=True, timeout=TIMEOUT)
    except FileNotFoundError:
        raise Unreadable(
            f"Reading {what} needs the updated container. Run ~/printshop/setup.sh on the Mac mini."
        ) from None
    except subprocess.TimeoutExpired:
        raise Unreadable("That took too long to read. Try a smaller file.") from None
    if result.returncode:
        raise Unreadable(f"Couldn't read that {what}.")
    return result.stdout.decode("utf-8", "replace")


def is_picture(raw):
    is_webp = raw[:4] == b"RIFF" and raw[8:12] == b"WEBP"
    return is_webp or raw.startswith((b"\x89PNG\r\n\x1a\n", b"\xff\xd8\xff"))


def from_picture(raw):
    """
    -> two readings, since each catches things the other misses: one that takes the picture as a block of rows
    (Tesseract's mode 6), and one that looks for scattered text (mode 11).
    """
    readings = [run(["tesseract", "stdin", "stdout", "--psm", mode], raw, "image") for mode in ("6", "11")]
    # The 1 in "x1" is easily misread
    return [re.sub(r"(?<!\w)[xX][tlI|](?!\w)", "x1", text) for text in readings]


def is_email(raw):
    start = raw[:4096].lstrip()
    two_headers = rb"(?:[A-Za-z][A-Za-z0-9-]*:[ \t].*\r?\n(?:[ \t].*\r?\n)*){2}"
    return bool(re.match(two_headers, start) and re.search(rb"(?im)^(from|subject|mime-version|received):", start))


def from_email(raw):
    """-> (the subject, the date or "", [the same order as web page and as plain text])"""
    message = email.message_from_bytes(raw, policy=email.policy.default)
    try:
        day = email.utils.parsedate_to_datetime(str(message["Date"])).date().isoformat()
    except (TypeError, ValueError, IndexError):
        day = ""
    versions = []
    for kind in ("html", "plain"):
        part = message.get_body(preferencelist=(kind,))
        if part is None:
            continue
        try:
            content = part.get_content()
        except (LookupError, UnicodeError):
            continue
        versions.append(from_html(content) if kind == "html" else content)
    if not versions:
        raise Unreadable("That email has no readable text.")
    return message["Subject"] or "", day, versions


def from_file(raw):
    """Text from a PDF, web page or text file."""
    if raw.startswith(b"%PDF-"):
        text = run(["pdftotext", "-layout", "-", "-"], raw, "PDF")
        if not text.strip():
            raise Unreadable("That PDF is a picture with no text in it. A screenshot of it will work.")
        return text
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        raise Unreadable(
            "That file type isn't supported. Use a screenshot, an .eml email, a PDF, or paste the text."
        ) from None
    if re.search(r"<(?:html|body|table|div|td)\b", text[:20000], re.IGNORECASE):
        return from_html(text)
    return text
