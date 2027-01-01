# Quickstart: Checking the New Server

How to see that it works. These commands exist once the step of [the plan](./plan.md#order-of-work) that makes them is done. All need
only Docker. None of them touches the live printshop.

## Every change

```bash
server/check.sh
```

Formats, checks, builds and tests both packages, builds `rules` for the browser, and looks for known security problems. Ends with `all good`.

## Compared with today's server

```bash
compare/run.py
```

Says how many tests, routes and files match, and lists each difference. Anything missing is an error too. See
[the comparison](./contracts/comparison.md) for what counts as the same.

To see that it notices: change a number in `server/rules/src/`, run it again, and it names the case and the place.

## What each visitor gets

```bash
compare/visitors.py
```

Asks for everything in [the list](./contracts/http-routes.md) as the owner, a guest and a stranger, and looks for marked secrets in what the
last two get. It ends without a `✗`.

## By eye

```bash
./preview.sh
```

Then open http://localhost:8097, a second printshop with a copy of the data. It isn't connected to a printer.

1. Weigh a spool, reload, and the weight is still there.
2. Open the Projects tab and play a video.
3. Read an order from a screenshot.
4. Make a guest link. Without a public address the page says why it can't, as today.

## Updating and going back

```bash
tests/update_helper.sh
```

```bash
compare/update.sh
```

Installs 1.0.0, 1.3.0 and 1.6.6 with real containers and made-up data, each on a throwaway computer: a container with a Docker of its own.
It adds something of every kind, updates, looks for it all, goes back to 1.6.6, and looks again. Releases before 1.6.0 have no
"Install" in the page, so those update with `git pull && ./setup.sh`. It also tries a server that doesn't start, and a test release. It
ends with `All of them work`, after about 4 minutes.
