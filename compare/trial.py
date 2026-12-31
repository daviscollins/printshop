#!/usr/bin/env python3
"""
The Rust server in the owner's printshop, and the Python one beside it on a copy. trial.sh uses this, in containers.

    trial.py addresses <data>            the printers' addresses, for the firewall
    trial.py connects <seconds> <which>  whether both have every printer that this one has, and keep them that long
    trial.py watch <folder>              looks at both pages every few seconds, and writes down what's different
    trial.py compare <folder>            what they showed, when they lost a printer, and what they recorded

It only ever reads: a GET of /api/state, as an open page does. What comes from the Bambu account isn't compared, since
only the owner's printshop has it.
"""

import ipaddress
import json
import os
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from same import AT_ONCE, Comparison

EVERY = 10  # seconds between two looks
TRIES = 5  # looks in a row in which something has to be different: one server can hear a report a moment sooner
BETWEEN_TRIES = 1.5  # seconds
AT_LEAST_EVERY = 600  # seconds between two lines, so that it shows when nobody watched
SILENT = 30  # seconds that one may have heard from a printer longer ago than the other
SHORT = 30  # seconds. A shorter time without a printer is an ordinary reconnection
# What a printer says about a spool. The rest is the owner's, or the Bambu account's
FROM_PRINTER = ("loaded", "loaded_in", "tagged", "in_print", "left")
RECORDED_FROM_PRINTER = ("rfid", "seen_in", "gone")
NOT_THE_REST = (*RECORDED_FROM_PRINTER, "seen", "cloud_id", "in_bambu", "bambu")
SERVERS = ("python", "rust")


# ── looking ──


def ask(server):
    """What a server's page shows, or None if it doesn't answer."""
    # Under this name both of them answer the owner, on the computer they run on
    request = urllib.request.Request(os.environ[server.upper()] + "/api/state", headers={"Host": "localhost"})
    try:
        with urllib.request.urlopen(request, timeout=8) as answer:
            return json.load(answer)
    except (OSError, ValueError):
        return None


def ask_both(pool):
    return dict(zip(SERVERS, pool.map(ask, SERVERS), strict=True))


def statuses(state):
    """{printer: online, offline, …}. A server that doesn't answer has none."""
    return {desk["id"]: desk["printer"]["status"] for desk in state["printers"]} if state else {}


def shown(state):
    """What the page shows that comes from the printers."""
    spools = {spool["id"]: spool for spool in state["spools"]}
    printers = {}
    for desk in state["printers"]:
        view = {key: value for key, value in desk["printer"].items() if key not in ("last", "error")}
        slots = [slot for unit in view.get("units", []) for slot in unit["slots"]]
        in_it = [spools[slot["spool"]] for slot in slots if slot.get("spool") in spools]
        printers[desk["id"]] = view | {"spools": [{key: spool[key] for key in FROM_PRINTER} for spool in in_it]}
    return printers


def differences(states):
    """{place: (Python's, Rust's)} for printers that both have. Losing one is noted apart from this."""
    if not all(states.values()):
        return {}
    a, b = (shown(states[server]) for server in SERVERS)
    both = [printer for printer in a if printer in b and a[printer]["status"] == b[printer]["status"] == "online"]
    found = Comparison(set(), time.time()).differences({p: a[p] for p in both}, {p: b[p] for p in both})
    found = {place: (one, other) for place, one, other in found}
    heard = [
        {desk["id"]: desk["printer"].get("last") or 0 for desk in states[server]["printers"]} for server in SERVERS
    ]
    for printer in both:
        if abs(heard[0][printer] - heard[1][printer]) > SILENT:
            found[f"{printer}.last heard"] = (heard[0][printer], heard[1][printer])
    if a.keys() != b.keys():
        found["printers"] = (list(a), list(b))
    return found


def look(pool):
    """-> (each server's statuses, how the Bambu account is doing, what stayed different)"""
    states = ask_both(pool)
    found = differences(states)
    for _ in range(TRIES - 1):
        if not found:
            break
        time.sleep(BETWEEN_TRIES)
        states = ask_both(pool)
        again = differences(states)
        found = {place: again[place] for place in found if place in again}
    account = states["rust"]["cloud"] if states["rust"] else {"status": "", "error": ""}
    return {server: statuses(states[server]) for server in SERVERS}, [account["status"], account["error"]], found


def watch(folder):
    before, written = None, 0
    with ThreadPoolExecutor(2) as pool:
        while True:
            began = time.time()
            online, account, found = look(pool)
            # The values can go on changing while the same thing is different
            what = online, account, sorted(found)
            if what != before or began - written > AT_LEAST_EVERY:
                with (folder / "watched.jsonl").open("a") as file:
                    line = {"at": began, "online": online, "account": account, "differs": found}
                    file.write(json.dumps(line, ensure_ascii=False) + "\n")
                before, written = what, began
            time.sleep(max(0, began + EVERY - time.time()))


def connects(seconds, known):
    """`known` had its printers first. The other one has to get all of them, without either losing one afterwards."""
    other = next(server for server in SERVERS if server != known)
    names = {"python": "The Python server on a copy", "rust": "Your printshop"}
    end, wanted, lost, had = time.time() + seconds, set(), dict.fromkeys(SERVERS, 0), False
    with ThreadPoolExecutor(2) as pool:
        while time.time() < end:
            states = ask_both(pool)
            has = {server: {p for p, now in statuses(states[server]).items() if now == "online"} for server in SERVERS}
            wanted = wanted or has[known]
            for server in SERVERS:
                lost[server] = 0 if wanted and wanted <= has[server] else lost[server] + 1
            had = had or not lost[other]
            if wanted and lost[known] >= 3:  # a look can come at an unlucky moment
                print(f"{names[known]} lost a printer once the other one connected")
                return False
            if had and lost[other] >= 3:
                print(f"{names[other]} got every printer, and lost one again")
                return False
            time.sleep(2)
    if not wanted:
        print("No printer is on, so there's nothing to compare")
    elif not had:
        print(f"{names[other]} didn't get a connection to every printer")
    else:
        print(f"Both have {'the printer' if len(wanted) == 1 else f'all {len(wanted)} printers'}")
    return bool(wanted) and had


# ── afterwards ──


def clock(seconds):
    return time.strftime("%b %d %H:%M", time.localtime(seconds))


def lasting(seconds):
    if seconds < 120:
        return f"{seconds:.0f} s"
    return f"{seconds / 60:.0f} min" if seconds < 7200 else f"{seconds / 3600:.1f} h"


def stretches(lines, is_so, until):
    """[(from, to)] for as long as something was so."""
    found, since = [], None
    for line in lines:
        if is_so(line) and since is None:
            since = line["at"]
        elif not is_so(line) and since is not None:
            found.append((since, line["at"]))
            since = None
    return found + ([(since, until)] if since is not None else [])


def gaps(lines, server, printer, until):
    return [
        (start, end)
        for start, end in stretches(lines, lambda line: line["online"][server].get(printer) != "online", until)
        if end - start >= SHORT
    ]


def unwatched(lines):
    pairs = zip(lines, lines[1:], strict=False)
    return [(a["at"], b["at"]) for a, b in pairs if b["at"] - a["at"] > AT_LEAST_EVERY + 60]


def compare_prints(python, rust, since):
    """Those that were printing during the trial. -> (what differs, how many whole ones both recorded)"""
    python, rust = ([p for p in prints if not p["ended"] or p["ended"] > since] for prints in (python, rust))
    comparison, found, whole = Comparison(set(), time.time()), [], 0
    if len(python) != len(rust):
        found.append(("how many", [p["name"] for p in python], [p["name"] for p in rust]))
    for one, other in zip(python, rust, strict=False):
        # The comparison only lets times be a little apart for a day, and a trial is longer
        near = [key for key in ("started", "ended") if one[key] and other[key] and abs(one[key] - other[key]) <= AT_ONCE]
        found += comparison.differences(one, other | {key: one[key] for key in near}, one["name"])
        is_over = one["ended"] and other["ended"] and one["result"] == other["result"] == "finished"
        whole += bool(is_over and one["started"] > since)
    return found, whole


def compare_spools(python, rust):
    """-> (what the printer says about them that differs, what else does)"""
    from_printer, others, known = [], [], {spool["id"]: spool for spool in rust}
    comparison = Comparison(set(), time.time())
    for spool in python:
        name, other = f"{spool['line']} {spool['color']}", known.pop(spool["id"], None)
        if other is None:
            others.append((name, "there", "not there"))
            continue
        # Only a finished spool can be gone, and the owner only finishes them in the Rust one
        recorded = [key for key in RECORDED_FROM_PRINTER if key != "gone" or spool["state"] == other["state"]]
        said, rest = [], []
        for one in (spool, other):
            said.append({key: one.get(key) for key in recorded} | {"grams": one["seen"].get("printer")})
            rest.append({key: value for key, value in one.items() if key not in NOT_THE_REST})
        from_printer += comparison.differences(*said, name)
        others += comparison.differences(*rest, name)
    return from_printer, others + [(f"{s['line']} {s['color']}", "not there", "there") for s in known.values()]


def told(differences):
    return [f"{place}: {one!r} and {other!r}"[:300] for place, one, other in differences]


def compare(folder):
    """Says it all, Python's first. -> whether nothing was different"""

    def read(name):
        return json.loads((folder / name).read_text()) if (folder / name).exists() else None

    begin, now, is_good = int((folder / "started").read_text()), time.time(), True
    watched = folder / "watched/watched.jsonl"
    lines = [json.loads(line) for line in watched.read_text().splitlines()] if watched.exists() else []
    if not lines:
        print("✗ Nobody has watched yet")
        return False

    def say(good, text, details=()):
        nonlocal is_good
        is_good = is_good and good
        print(f"{'✓' if good else '✗'} {text}", *details, sep="\n    ")

    print(f"  The trial began {clock(begin)}, {lasting(now - begin)} ago")
    missed = unwatched([{"at": begin}, *lines, {"at": now}])
    say(not missed, "watched all the time" if not missed else "nobody watched for a while", spans(missed))
    for printer in sorted({printer for line in lines for online in line["online"].values() for printer in online}):
        python, rust = (gaps(lines, server, printer, now) for server in SERVERS)
        only_rust = [(a, b) for a, b in rust if not any(c - 60 < b and a < d + 60 for c, d in python)]
        text = f"printer {printer}: Python was without it {len(python)} times, Rust {len(rust)} times"
        say(not only_rust, text, spans(only_rust, "only Rust: ") + spans(python, "Python: "))
    shown_differently = {place: values for line in lines for place, values in line["differs"].items()}
    details = []
    for place, (one, other) in shown_differently.items():
        times = stretches(lines, lambda line, place=place: place in line["differs"], now)
        in_all = lasting(sum(b - a for a, b in times))
        details.append(
            f"{clock(times[0][0])}, {len(times)} times, {in_all} in all, {place}: {one!r} and {other!r}"[:300]
        )
    say(not details, "they showed the same" if not details else "they showed something different", details)

    found, whole = compare_prints(read("data/prints.json") or [], read("rust/prints.json") or [], begin)
    text = f"they recorded the same prints, {whole} of them whole" if not found else "they recorded prints differently"
    say(not found, text, told(found))
    said, others = compare_spools(
        *((read(f"{one}/library.json") or {"spools": []})["spools"] for one in ("data", "rust"))
    )
    text = "they recorded the same about the spools" if not said else "they recorded spools differently"
    say(not said, f"{text}, as far as the printers say it", told(said))

    # Python doesn't have the account here, so this can only be looked at
    status, error = lines[-1]["account"]
    trouble = stretches(lines, lambda line: line["account"][0] not in ("ok", "off", ""), now)
    say(
        status in ("ok", "off"),
        f"Rust's Bambu account: {status or 'no answer'} {error}".rstrip(),
        spans(trouble, "not ok: "),
    )
    if others:
        print("  Also different in the library. The owner's own changes and the Bambu account only reach the Rust one:")
        print(*(f"    {line}" for line in told(others)), sep="\n")
    return is_good


def spans(times, what=""):
    return [f"{what}{clock(a)}, {lasting(b - a)}" for a, b in times]


def addresses(data):
    """Only home addresses can be a printer's."""
    saved = json.loads((data / "printer.json").read_text())
    found = {entry["ip"] for entry in (saved, *saved.get("more", [])) if entry.get("ip")}
    found = {str(ipaddress.IPv4Address(ip)) for ip in found if ipaddress.ip_address(ip).is_private}
    print(*sorted(found))
    return bool(found)


if __name__ == "__main__":
    sys.stdout.reconfigure(line_buffering=True)
    what, given = sys.argv[1], sys.argv[2]
    if what == "watch":
        watch(Path(given))
    elif what == "connects":
        sys.exit(not connects(float(given), sys.argv[3]))
    else:
        sys.exit(not {"addresses": addresses, "compare": compare}[what](Path(given)))
