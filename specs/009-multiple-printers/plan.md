# Implementation Plan: Several Printers, a Desk for Each

**Branch**: `009-multiple-printers` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

## Summary

Each printer gets its own connection, upkeep and desk, over one library of spools, prints and accessories. The page
gets every desk at once and shows one, picked in a tray at the top, so the top desk and the Equipment tab always
change together. Saved data only gains fields: what's there now is the first printer's. The most careful work isn't
the desks but the syncing, where a second printer would today close the first one's prints and reopen its finished
spools. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`, with added fields and no conversion

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: with four printers, opening and switching feel as they do with one

**Constraints**: read-only toward every printer; one lost connection never affects another; one printer looks as before

**Scale/Scope**: one owner, no set limit on printers, tried with four; all seven models in any mix

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | No conversion, only added fields. Removing a printer keeps all but its code. Tested against files from before | Pass |
| II. Read-only | The same status request to each, with each model's own limit. Bambu's cloud is asked no more often | Pass |
| III. Closed by default | Two new owner-only routes. The id guests get isn't the serial. Guest data is tested for every printer. No firewall change | Pass |
| IV. Small | No dependency. One new server module, `printers.py`, which owns the list. Somebody with two printers asked, so it isn't hypothetical. A printer is never guessed | Pass |
| V. Checked | Tests with two printers reporting in turn. Two real ones can't be tried here, and that is said | Pass |
| VI. Interface | The tray was picked from three on the demo. The finished one is approved there too. Only `translate` moves, by `prefs` | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/009-multiple-printers/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/http-api.md, contracts/desk.md
├── mockups/desks.js, mockups/build.sh
├── checklists/requirements.md
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/server.py
app/printshop/     printers.py (new: the list, and a follower for each),
                   printer.py, setup_wizard.py, state.py, web.py, spool_sync.py, library.py,
                   print_log.py, usage.py, maintenance.py, accessories.py, tool_items.py,
                   order_import.py, projects.py, project_view.py
web/src/           store.svelte.ts, types.ts, App.svelte,
                   lib/desks.ts (new: picks a desk from the state), shell/DeskTray.svelte (new),
                   equipment/fits.ts (new: which models an accessory fits),
                   equipment/, printer/, projects/projects.ts, setup/Wizard.svelte,
                   shell/Settings.svelte, demo/, styles/
tests/             test_printers.py (new), and those of each module changed
PRINTSHOP.md, ARCHITECTURE.md, README.md
```

**Structure Decision**: the existing layout. `printers.py` is new because no module owns "all printers", and
`printer.py` stays about one.

## Order of work

Each step leaves an installation with one printer working as before.

1. **Room for several, still with one**: ids, `printers.py`, a follower with its own settings, `printers` in the
   state, and the store putting the desk's back where the page reads it. Nothing to see.
2. **Syncing** (User Story 2): slot keys, `seen_in`, appearances, running prints and joins for each printer. This
   comes before anyone can add a second, so no version can mix up weights.
3. **Adding and switching** (User Story 1): the wizard, the tray on both desks, the top and Equipment desks changing
   together, the desk remembered.
4. **Accessories** (User Story 3): `in_use`, then the boards and `for_models`.
5. **Upkeep** (User Story 4).
6. **Changing and removing** (User Story 5).
7. **Demo, README, manual** (User Story 6). The demo's part of each step is built with it, since that is where it's
   tried.

"Add printer" stays hidden until steps 2 to 5 are in. Until then a second printer could share upkeep or accessories
with the first by mistake.

## Risks

- **Weights and prints of two printers mixing.** The worst outcome, and hard to undo. So step 2 goes first, with
  tests that send two printers' reports in turn.
- **`accessories.py` changes most.** Nearly every rule there says "the printer". Its tests have to pass unchanged for
  one printer before any are added.
- **Untagged spools set in Bambu's app** may need picking by hand with several printers, if Bambu doesn't say which
  printer they're in.
- **Never tried on two real printers.** The person with an H3C and a P3C could be the first, both also in beta. The
  release notes should ask.

## Before release

The owner approves the visible changes on the dev demo. It's a MINOR release: something new, with nothing to do on
updating, and the last version can still read the data. The README's screenshots show one printer and stay valid.

## Complexity Tracking

None.
