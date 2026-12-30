# Quickstart: Checking the New Server

How to see that it works. These commands exist once the step of [the plan](./plan.md#order-of-work) that makes them is done. All run in the
`rust` worktree, `.claude/worktrees/rust`, and need only Docker. None of them touches the live printshop.

## Every change

```bash
server/check.sh
```

Formats, checks, builds and tests both packages, builds `rules` for the browser, and looks for known security problems. Ends with `all good`.

## Compared with today's server

```bash
compare/run.py --so-far
```

Says how many tests, routes and files match, and lists each difference. Without `--so-far` anything missing is an error too. See
[the comparison](./contracts/comparison.md) for what counts as the same.

To see that it notices: change a number in `server/rules/src/`, run it again, and it names the case and the place.

## What each visitor gets

```bash
compare/visitors.py
```

Asks for everything in [the list](./contracts/http-routes.md) as the owner, a guest and a stranger, and looks for marked secrets in what the
last two get. It ends without a `✗`.

## After a fix on `dev`

```bash
git merge dev && compare/record.py && server/check.sh
```

Fails in the test of the fix until the new server has it. If only the page changed, nothing fails.

## By eye

```bash
./rust-site.sh
```

Then open https://printshop-rust.local beside https://printshop-dev.local. Each device trusts it once, at `http://printshop-rust.local/ca.crt`.

1. The desk shows the made-up printer, and its progress moves.
2. Weigh a spool, reload, and the weight is still there.
3. Open the Projects tab and a 3D view, and play a video.
4. Read an order from a screenshot.
5. Make a guest link. Without a public address the page says why it can't, as today.

## Updating and going back

```bash
tests/update_helper.sh
```

```bash
compare/update.sh
```

Installs 1.0.0, 1.3.0 and 1.6.2 with real containers and made-up data, each on a throwaway computer: a container with a Docker of its own.
It adds something of every kind, updates, looks for it all, goes back to 1.6.2, and looks again. Releases before 1.6.0 have no
"Install" in the page, so those update with `git pull && ./setup.sh`. It also tries a server that doesn't start, and a test release. It
ends with `All of them work`, after about 4 minutes.

## The trial, only when the owner has said so

```bash
compare/trial/test.sh
```

Tries the trial on throwaway computers: a whole one, one that's undone, a printer that takes only one connection, and a server that
doesn't start. It ends with `All of them work`.

```bash
./trial.sh start
```

The owner's printshop now has the new server, and today's is at `http://printshop-python.local`, on a copy.

```bash
./trial.sh compare
```

After three days with at least one whole print there's no ✗, and `./trial.sh stop` gives the owner's printshop today's server back.
The data from before the trial stays in `updates/before-trial` until the owner removes it.
