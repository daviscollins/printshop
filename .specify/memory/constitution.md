# printshop Constitution

## Core Principles

### I. The Owner's Files and History Are Never Lost

- Model, photo and video files in the projects folder MUST NOT be overwritten or deleted.
  A changed model is a new file.
- Writing `project.json` or a data file MUST keep what is already there, including fields the
  code doesn't know.
- A data file that can't be read MUST be kept aside, never silently replaced. printshop MUST NOT
  start with a damaged filament library.
- Weights entered by hand MUST survive syncing.

Rationale: the data is the only record of what was designed, printed and left on the shelf.

### II. Read-Only Toward the Printer and Bambu

- The printer MUST be sent nothing but a status request.
- Calls to Bambu's cloud MUST NOT change anything in the account, apart from signing in.
  Changes made in printshop stay in printshop.
- Bambu's APIs are unofficial: requests MUST be kept slow and back off after failures, and a
  failed or changed response MUST NOT damage local data.

Rationale: a tracker must never be able to affect a print, or get an account blocked.

### III. Closed by Default

- Only the owner may change anything. Guests look, and never see secret projects, costs or
  secrets. Every new route and every new piece of page data MUST enforce this, and fail toward
  hiding.
- The containers MUST keep their restrictions: no capabilities beyond what the firewall needs,
  no new privileges, read-only filesystems, loopback-only ports, and network access limited to
  what is named in the firewall rules.
- The Mac app has no containers. Its server MUST run as the owner's own user and be limited as far
  as macOS allows: in the files it can reach, what it can start and what it can connect to. Where
  that falls short of the containers MUST be written in the README and approved by the owner.
- The repository is public. Secrets, anything from `data/` and details of one installation
  MUST NOT be committed, logged or put in documentation.

Rationale: it can be reachable from the internet and sits on a home network.

### IV. Small and Built on the Platform

- The server is written in Rust. Each package it uses MUST be listed in `server/PACKAGES.md` with
  what it's for and why it isn't written here, have a fixed version, and be checked for known
  security problems before a release. Cryptography and the parsing of compressed files MUST come
  from packages.
- The page uses Svelte and TypeScript, and the browser's own features before any package.
- A new runtime dependency, framework, service or database MUST be justified in the plan by
  what the platform can't do.
- Data stays in JSON files that the owner can read, back up and fix by hand.
- It is built for a single owner. Features for hypothetical users or scale MUST NOT be added.
  New printer or AMS code MUST NOT add assumptions that hold only for one setup.

Rationale: one person maintains this, and it has to keep working with little upkeep.

### V. Checked Before It's Done

- A change in server or page logic MUST add or update tests for that behavior. Tests MUST NOT
  touch the real printer, Bambu account or data.
- The checks for every part that changed MUST pass before a commit (see Development Workflow).
- A visible change MUST be looked at as rendered, not judged from the code.
- What could not be verified MUST be said, not implied to work.

Rationale: the page runs against real data, so mistakes land immediately.

### VI. A Calm, Aligned, Faithful Interface

- Text, edges, spacing and sizes MUST line up with their neighbors, checked by measuring or
  looking.
- A visual change MUST be shown before and after, and approved, before it lands on `dev` or is
  deployed. Refining a design keeps the design.
- Words in the app MUST be few. A label says it alone where it can; help under it is at most one short line, and only
  what's needed to act. Explanations belong in the manual or README, not on the page.
- Drawings of real tools and hardware MUST be true to the real thing.
- Anything that moves MUST follow the motion settings in `prefs`, and animate only
  `translate`, `scale`, `rotate` and `opacity`, apart from canvas and WebGL drawing and the
  exceptions the manual lists.

Rationale: how the desk looks and feels is a large part of what printshop is.

## Operating Constraints

- `PRINTSHOP.md` is the working manual and holds the detail this constitution leaves out. It
  MUST be updated in the same change as the behavior it describes.
- In containers, printshop runs as its own compose project in OrbStack, behind Caddy. On the home server, the
  server's own guide also applies, and the manual wins where they differ for this app.
- `PRINTSHOP.local.md` and `.env` hold what is particular to an installation.
- The demo MUST keep building, using only made-up data.

## Development Workflow

- A change the owner can see or click MUST be tried by them on the dev demo at
  `printshop-dev.local` and approved before it is pushed. The owner's own installation is not a
  test site: the workflow MUST NOT ask them to try or check anything on it without a specific
  need. It has a real P2S, so it MAY be smoke tested by looking, without changing its data. A fault found there
  is reproduced and its fix tried on the dev demo. A change with nothing to see there rests on
  tests. The repository is public. Changes to documents alone need no trial.
- Approved work lands on `dev`. `main` holds releases only: when the owner releases,
  it gets one commit with everything on `dev` plus the finished page, tagged `vMAJOR.MINOR.PATCH`. Every release
  MUST contain the finished page, and `dev` MUST NOT. MAJOR: an update needs the
  owner to do something, or saved data no longer works with the old version. MINOR: something
  new. PATCH: fixes only. Published tags MUST NOT be moved. Every release MUST have notes on GitHub,
  published right after its tag, that say what changed and how to update.
- Unfinished work MUST NOT be made in the live installation's folder. It is made in the `next`
  worktree branch, which is never pushed. There are no pull requests. Published history MUST
  NOT be rewritten without the owner's approval.
- Server changes: `server/check.sh` and `compare/visitors.py`. The branch `python` holds the earlier server,
  for reference and emergencies, and gets no changes.
- Page changes: `npm run check` and `npm test` in `web/`.
- `npm run build` deploys the page at once. A change to both page and server MUST be built and
  restarted together.
- Before a commit, what is staged MUST be checked for anything private.

## Governance

This constitution takes precedence over other practices in this repository. Specs, plans and
tasks MUST be checked against it; a plan that departs from a principle MUST say why, and the
owner decides.

The owner approves amendments. Versions follow semantic versioning: MAJOR for removing or
redefining a principle, MINOR for a new principle or section or materially wider guidance,
PATCH for wording. Each amendment updates the version and date below, and any conflicting text
in the manual.

**Version**: 2.2.0 | **Ratified**: 2026-12-26 | **Last Amended**: 2027-01-01
