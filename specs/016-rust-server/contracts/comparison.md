# Contract: The Comparison

What FR-018 and FR-019 ask for. It lives in `compare/`, is written in Python, and uses today's tests for its made-up data. Nothing
in it comes from a real installation.

## 1. Recordings of rules

`compare/record.py` runs today's tests and notes what goes into and comes out of chosen functions. It writes one file for each kind to
`server/rules/tests/recorded/`, without repeats.

```json
{"what": "spools", "from": "2728287", "zone": "America/New_York", "cases": [
{"call": "library.use", "now": 1798000000, "of": {"…": "…"}, "given": [{"id": "…", "grams": 5}], "gives": null, "left": {"…": "…"}}
]}
```

`of` and `left` are what the function belongs to, before and after. A refusal has `refuses` with its wording instead of `gives`.

- `from` is the commit on `dev` it was made with. Carrying a fix over means recording again, and Rust's tests then fail until it has
  the fix.
- Every sequence of printer reports is replayed for all seven models, not only the one its test had.
- Kinds: printer reports, tools, spools from printer and cloud, upkeep, parts, orders as text, names of models, projects, usage.

## 2. Both servers running

`compare/run.py [case...]` starts both on copies of the same folder, gives them the same steps, and compares each answer and, at the
end, every file.

```json
{"name": "weigh a spool", "data": "1.6.1", "as": ["owner", "guest"], "steps": [
  {"post": "/api/spool", "body": {"line": "PLA", "left": 640}, "keep": {"spool": "id"}},
  {"post": "/api/use", "body": {"id": "$spool", "grams": 12}},
  {"says": {"gcode_state": "RUNNING"}, "printer": "192.168.1.20"},
  {"get": "/api/state"}
]}
```

A case can also have `files` to start with, `printers`, and what `bambu` and `github` reply. Other steps are `head`, `put`, `write`,
`restart`, `wait`, `helper`, `hangs_up`, `falls_silent`, `sends` (bytes that make no sense, from a printer), `at_once` (several
devices ask at the same moment) and a `post` with `passkey`, which signs like Face ID would. The programs run in a container without a network, so nothing in it can reach a real
printer, Bambu or GitHub. A case that differs is run once more, and only counts if it does so again.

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
  One case does something of every kind for a week, and has today's server go on from there.

## What counts as the same

| | |
|---|---|
| Random ids and tokens | matched by where they first appear, and then the same everywhere |
| Times | within 2 seconds |
| Numbers | equal, however written |
| The order of fields | doesn't matter in answers. It does in files, apart from what a part only has once it means something, such as `fits`: today it goes last as it comes up |
| Everything else | exactly equal, or on the list below |

`compare/accepted.json` lists accepted differences: the case, the place, both values, why, and the date the owner approved it. An entry
that no longer matches anything fails too.

### Differences found so far

They're in `compare/accepted.json`, each with its reason. The owner approved them on 2026-12-30. The last one here can't
be made to happen from outside, so it isn't in that file. In short:

| What | Today's server | The new one |
|---|---|---|
| A change whose body isn't JSON | 400 with Python's own words, such as "Expecting value" | 400 "Bad request" |
| Methods such as `PUT` | 501 with a page in Python's words | 501 "Unsupported method", as JSON |
| `Transfer-Encoding`, two lengths or two hosts | taken as a request without a body, or the first one counts | refused, since they can mean two things |
| Saving settings with fields it doesn't know | they're lost | they're kept (FR-006) |
| A data file with fields of the wrong kind | goes on with them, and writes them as it read them | they stay as they were, after a copy went to `backups/odd-…` |
| The library's backup of the day it was installed | setup can save twice in one change, so the copy is from halfway through | the copy is from before the second change |
| Starting with a damaged library | it stops, but may have added `printer.json` by then | it stops and leaves the folder as it was |
| A mistake while answering | the connection ends without an answer | 500 "Something went wrong" |

The page causes none of the first three.

## What it reports

```text
cases       31 of  88   40 s
tests      412 of 497   20 have nothing planned
routes      31 of  68
files        9 of  14
different    1
  spools: weighed, as owner, step 2, GET /api/state: body.spools[0].left
    today  640
    new    641
missing      1
  POST /api/order/read                         3 cases
```

The numbers above only show the form. It ends with an error if anything is different or missing, or if an accepted difference isn't
approved. `--so-far` allows what's missing and what isn't approved, for use while building.

- `compare/tests.json` lists every one of today's tests with what takes its place: `recorded: <function>`, `case: <name>` or
  `rust: <file>::<test>`. With none, it has nothing planned. `compare/record.py` keeps the recorded ones up to date, and only counts a
  test if everything it asks of the server is recorded. A test that's new, gone or names something that doesn't exist is an error.
- `compare/built.json` says which files, stand-ins and visitors the new server takes care of so far. The rest counts as missing, not as
  different. Its `without` lists the fields that parts which aren't built yet would add to an answer or a file. A route that isn't built says so itself, with a 501.
- A whole run also writes one of each form of answer to `web/src/types.check.ts`, which Git ignores. `npm run check` in `web/` then says
  where an answer lacks something that `types.ts` promises, or has it as something else. Fields that the page doesn't know are fine.
- `compare/test_compare.py` checks the comparison: today's server beside itself has no differences, and one thing changed is found.

## Afterwards

Today's server isn't in the project any more since 1.7.0. `compare/container.py` unpacks it from the history, from the commit it names, which
is also the tip of the branch `python`. So parts 2 and 3 go on working, and GitHub runs them after each push. `compare/record.py` and
`compare/behind.sh` are gone: the recordings of part 1 stay as the new server's own tests, and don't change any more.

What the new server does differently on purpose goes in `compare/accepted.json`, with the reason.
