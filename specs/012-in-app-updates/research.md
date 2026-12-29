# Research: Updates From Within Printshop

Tried on 2026-12-29 on the owner's Mac (macOS 27.3.1, Docker 29.8.2 in OrbStack), with throwaway folders and without touching
the running printshop.

## 1. Who does the installing

- **Decision**: a script on the computer, started by the system when a request file appears, that ends when it's done.
- **Rationale**: the container has a read-only system, no privileges and no way to the computer. Only something outside can
  replace it. Starting on demand means nothing runs in between, and nothing listens on the network.
- **Tried**: a temporary LaunchAgent watching a folder (`WatchPaths`), with a container writing to it. All three requests started
  the script within about a second. `ThrottleInterval` was set to 1, because launchd's usual 10 seconds would use up the time
  the page waits.
- **Not tried**: the same on Linux with a systemd path unit, and with Docker Desktop on a Mac.
- **Alternatives considered**:
  - Docker's socket in the container, or in a second container such as Watchtower: control over Docker is control over the
    computer.
  - A script that looks every few seconds, like `bonjour.sh`: works, but runs forever for something used once a month.
  - A small web server on the computer: something new to reach and to protect, and the firewall would have to let it through.

## 2. What the container can and can't make the helper do

A container that was broken into can write anything to the request folder. So:

- **Decision**: the request is one version number and an id. The helper checks their shape, and looks the newest release up
  itself. The worst a false request can do is install the newest official release.
- **Decision**: requests and progress are in separate folders, and the container can only read the second. If the helper wrote
  where the container can, a link put there could send that write to any of the owner's files.
- The helper ignores anything in the request folder that isn't a plain, small file, and never repeats its contents.
- When copying the data aside, links are copied as links and not followed.

## 3. Finding out about releases

- **Decision**: the server uses `GET /repos/daviscollins/printshop/releases`, without signing in.
- **Tried**: 60 requests an hour are allowed for each home address. A repeated request with the `ETag` answered 304. It still
  counted toward the limit here, which doesn't matter at one a day.
- The firewall already lets the container reach the internet, so no rule changes.
- **Decision**: the helper uses `https://github.com/daviscollins/printshop/releases/latest`, which redirects to the newest
  release that isn't a draft or a trial. Tried: it gave `…/releases/tag/v1.5.0`. That needs no JSON, which Bash can't read.
- **Alternatives considered**: `git ls-remote --tags` in the helper, but a tag isn't yet a published release, and stays when a
  release is withdrawn.

## 4. Moving the folder to a release

- **Decision**: in the folder itself, with `git merge --ff-only` forward and `git reset --keep` back. The images are built
  beforehand from an unpacked copy (`git archive`).
- **Changed while building**: back is `git reset --hard`. A switch that's cut off leaves files of both versions, and `--keep` would
  keep those. Nothing is lost by it, since the helper refuses to start when files were changed by hand.
- **Rationale**: the folder stays an ordinary clone on `main`, so `git pull` and `./setup.sh` go on working by hand. Both
  commands refuse to run over files changed by hand.
- **Tried** on a clone: from v1.4.1 to v1.5.0 and back, exactly on the tag each time. With a changed `README.md`, git refused and
  left everything as it was.
- With issue 3, a release's commit holds the finished page, so this moves the page too. It only works if each release descends
  from the one before, which that work has been told.
- **Alternatives considered**: a folder for each version and a link to the current one. Switching is neater, but it moves
  `data/`, `.env` and every path in Caddy and launchd for existing installations.

## 5. Is it really the project's release

- **Decision**: the address is written in the helper, not read from the clone or the request. Git checks that everything it
  fetched is whole, and https that it came from GitHub.
- **Recommended**: turn on GitHub's immutable releases, so that a published tag can't be moved to other code. The constitution
  already forbids it, but nothing enforces it: the setting is off as of today.
- **What this doesn't cover**: someone who takes over the owner's GitHub account can publish a release. That's true for
  `git pull` too, but here one click in a page is enough. Signing releases with a key kept off GitHub would cover it.
- **Alternative considered**: requiring such a signature now. The owner would have to look after a key, and losing it would
  strand every installation. It can be added in a later release, since the helper is updated along with the rest.

## 6. Knowing the installed version

- **Decision**: a file written with the page when it's built.
- **Alternatives considered**: a version in the source goes wrong on `dev`, which would go on claiming the last release. Writing
  it in `setup.sh` misses updates done without it. Giving the container `.git` shows it more than it needs.

## 7. Going back

- **Decision**: always go back after a failure or a power cut once the switch has begun, and never try to finish. One path to
  test, and it ends at a version known to work.
- The data isn't put back. The version before can read what a release that isn't big has written, by the rule for version
  numbers. Putting it back could lose something the owner did in between.
- The current images get a second name before building, since the new ones take over theirs.
- The container is stopped, not only replaced: Docker's `unless-stopped` leaves a stopped one alone after a restart.

## 8. Showing notes

- **Decision**: a small reader for the Markdown that the notes really use: headings, lists, bold, code, code blocks and links to
  http(s). Everything else is shown as plain text.
- **Alternatives considered**: a Markdown package, which the constitution asks to avoid. HTML made by GitHub, which would mean
  inserting someone else's HTML into the owner's page.

## 9. Still to find out while building

| Question | How |
|---|---|
| How long an update takes, and how long printshop is away | On the owner's Mac, with a second copy: 21 s, away for 7, with a rebuilt image. A release that doesn't start: back after 2 min 39 s. On Linux: 19 to 21 s, away for 6 to 7, with or without a rebuilt image; back after 2 min 28 s |
| Whether an OrbStack Linux machine can run printshop's containers, firewall included | Yes, on Ubuntu 24.04 with an isolated machine. The firewall blocked printshop from the machine and an ordinary container not. Docker needed the `vfs` storage driver there, since such a machine may not mount overlays |
| Whether lingering can be turned on without a password over SSH | Yes, over SSH, once polkit is there. Without a sign-in session it only works with the user's name, so setup gives it |
| Whether macOS lets the helper into a clone in Documents or on the Desktop | Setup's test request tells each owner |

Also tried on that machine, each time during a real update to a good release:

| Cut off | How | After starting again |
|---|---|---|
| `preparing` | Shut down | Old version, `failed cut-off`, 2 s |
| `switching` | Every process killed, then stopped | Old version, `put-back cut-off`, 10 s |
| `starting`, files just switched | The same | Old version, `put-back cut-off`, 10 s |
| `starting`, 6 s later | The same | Old version, `put-back cut-off`, 21 s |

Spools, settings and `.env` were the same after all of it, and the next update worked. OrbStack's machines share a kernel, so
nothing that was still waiting to be written to the disk got lost, as it could in a real power cut. Sign-ins and guests' links
weren't compared: they need a web address. Docker Compose 2.40 can't work in a folder with a `%` in its path.
