# Quickstart: Checking That Updates Work

None of this uses the owner's own printshop. Formats are in [contracts/](./contracts/).

## 1. Tests

These don't depend on each other, so run them at the same time.

```sh
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
(cd web && npm run check)
(cd web && npm test)
tests/update_helper.sh        # on the computer itself, not in the image
```

`update_helper.sh` makes throwaway repositories with releases 1.0.0, 1.0.1, 1.1.0 and 2.0.0, and stand-ins for `docker` and
`curl`. Expected:

- 1.0.1 to 1.1.0 ends in `installed`, exactly on the tag, with `data/` and `.env` unchanged.
- Every reason in the data model comes up once, and the folder is then as it was.
- The helper is killed at the start of each step and started again: it ends on one whole version each time.
- Requests that are too long, a link, a folder, or have `; rm`, `../` or a newline in the version do nothing.
- A link in `data/` is copied as a link.

## 2. On the demo (`./dev-site.sh`, https://printshop-dev.local)

1. "Update available" is beside Settings. Open it: both versions, and notes of two releases. Close it: the notice is gone, and
   Settings still says it.
2. Install it: a step at a time, a restart, then the page comes back as the new version.
3. Play the failed update: it says what happened, that the old version is running, and what to do.
4. With a print running, the dialog mentions it before installing.
5. Look at it on a phone, folded, in Safari and in Chromium, and with "No animations". Measure that rows, buttons and text line up.
6. As a guest: nothing of it anywhere.

## 3. A real update, on Linux

In a new Linux machine under OrbStack, with Docker, git and curl. Remove it afterwards.

1. Clone a release made for this test and run `UPDATES=1 ./setup.sh`. Setup says that the helper answered.
2. Publish nothing: point the helper at a test repository on that machine, which only its tests can do.
3. Install from the page. Note the total time, and how long the page was away, with the images unchanged and with a changed
   `Dockerfile` (SC-003). Compare spools, settings, sign-ins and guests' links before and after.
4. Install a release whose server doesn't start: the version before is back within 5 minutes (SC-004).
5. Stop the whole machine during `preparing`, `switching` and `starting`, and start it again. Each time printshop comes back as one
   whole version by itself.
6. `UPDATES=0 ./setup.sh`: the unit is gone, and the page shows commands that work when pasted.
7. In the container, try to write to `updates/status` and `/app`, and look for Docker's socket: none of it works.

## 4. On a Mac

launchd's part is tried with a second copy in another folder, with its own container names, port and LaunchAgent name, and removed
afterwards. It doesn't touch Caddy or `/etc/hosts`. Install from the page, once with success and once with a failure, and restart
the helper halfway.

A restart of the Mac itself isn't part of this, since it runs other things. What's covered instead is the machine in step 3.
