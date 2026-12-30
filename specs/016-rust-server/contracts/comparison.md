# Contract: The Comparison

What FR-018 and FR-019 ask for. It lives in `compare/`, is written in Python, and uses today's tests for its made-up data. Nothing
in it comes from a real installation.

## 1. Recordings of rules

`compare/record.py` runs today's tests and notes what goes into and comes out of chosen functions. It writes one file for each kind to
`server/rules/tests/recorded/`, without repeats.

```json
{"what": "printer reports", "from": "2728287", "cases": [
  {"model": "P1S", "picked": "", "reports": [{"…": "…"}], "then": {"known": {}, "view": {}}}
]}
```

- `from` is the commit on `dev` it was made with. Carrying a fix over means recording again, and Rust's tests then fail until it has
  the fix.
- Every sequence of printer reports is replayed for all seven models, not only the one its test had.
- Kinds: printer reports, tools, spools from printer and cloud, upkeep, parts, orders as text, names of models, projects, usage.

## 2. Both servers running

`compare/run.py [case...]` starts both on copies of the same folder, gives them the same steps, and compares each answer and, at the
end, every file.

```json
{"name": "weigh a spool", "data": "one-printer", "as": "owner",
 "steps": [{"post": "/api/spool", "body": {"id": "…", "left": 640}}, {"get": "/api/state"}]}
```

| Stand-in | How the servers are pointed at it |
|---|---|
| Printer, speaking MQTT over TLS | `BAMBU_MQTT_PORT`, and an address in `printer.json` |
| Bambu account | `BAMBU_API` |
| GitHub's releases | `RELEASES_API` |
| The update helper | `UPDATES_DIR` |

- Starting data: a new installation, one as each of 1.0.0, 1.3.0 and 1.6.1 left it, several printers, one with odd and damaged
  files, and one with unknown fields.
- Each case is run as the owner, a guest and a stranger where that makes a difference.
- **Going back**: the new server makes the changes, then today's starts on the result and is compared with one that made them itself.

## What counts as the same

| | |
|---|---|
| Random ids and tokens | matched by where they first appear, and then the same everywhere |
| Times | within 2 seconds |
| Numbers | equal, however written |
| The order of fields | doesn't matter in answers. It does in files |
| Everything else | exactly equal, or on the list below |

`compare/accepted.json` lists accepted differences: the case, the place, both values, why, and the date the owner approved it. An entry
that no longer matches anything fails too.

### Differences found so far

Phase 2 was compared by hand: 339 requests to both servers, as the owner, a stranger and another website. These differ, and wait for the
owner's approval:

| What | Today's server | The new one |
|---|---|---|
| A change whose body isn't JSON | 400 with Python's own words, such as "Expecting value" | 400 "Bad request" |
| Methods such as `PUT` | 501 with a page in Python's words | 501 "Unsupported method", as JSON |
| `Transfer-Encoding`, two lengths or two hosts | taken as a request without a body, or the first one counts | refused, since they can mean two things |
| Saving settings with fields it doesn't know | they're lost | they're kept (FR-006) |
| A data file with fields of the wrong kind | goes on with them | a copy goes to `backups/odd-…` before it's written |
| A mistake while answering | the connection ends without an answer | 500 "Something went wrong" |

The page causes none of the first three.

## What it reports

```text
rules     412 of 497 tests have a recording that passes
routes     31 of  68
files       9 of  14
different   2   weigh a spool: /api/state spools[0].left 640 / 641
missing    27   /api/order/read …
```

The numbers above only show the form. It ends with an error if anything is different or missing. `--so-far` allows missing, for use while
building.

## Afterwards

`compare/` goes away with today's server, before the release for everyone. The recordings stay as the new server's own tests, as do the
requests and answers of part 2.
