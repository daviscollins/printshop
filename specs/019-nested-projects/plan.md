# Implementation Plan: Projects in Folders of Folders

**Branch**: `019-nested-projects` (made on `next` in the dev worktree) | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

## Summary

A project is known by its path in 3D Prints instead of its folder's name. The server finds projects at any depth, keeps secret ones
hidden whatever is around them, and follows them when folders move. Groups exist only on the page, made from those paths. The page
gets groups that open as cards, a list beside the carts, and choosing by typing.

## Technical Context

**Language/Version**: Rust (server), TypeScript and Svelte 5 (page)

**Primary Dependencies**: none new

**Storage**: JSON files in `data/`. One new one, `places.json` ([data-model.md](./data-model.md)); `move_projects` in `settings.json`

**Testing**: `server/check.sh`, `compare/visitors.py`, `npm run check` and `npm test` in `web/`

**Target Platform**: the container on a Mac or Linux; current browsers, computer and phone

**Performance Goals**: with 300 projects the tab is usable at most 0.5 s later than with 30 (SC-002); a change shows within 30 s
(SC-003). The server is already fast enough ([research.md](./research.md), section 8)

**Constraints**: never overwrites or deletes in 3D Prints; moves a folder only when asked; a flat library looks as before

**Scale/Scope**: a real library of about 700 model files; checked with 300 projects and 2,000 files

## Constitution Check

| Principle | How this stands |
|---|---|
| I. Files and history are never lost | Pass. Moving on the page is one rename, off by default. Earlier saves and matched prints follow. An unreadable `places.json` is set aside |
| II. Read-only toward printer and Bambu | Pass. Nothing changes there |
| III. Closed by default | Pass. One place decides what's hidden, and in doubt it hides. Groups come from what a guest already gets. New fields are left out for guests until listed. One limit with older versions, below |
| IV. Small, built on the platform | Pass. No packages. No groups in the server. For a real library, not a guessed one |
| V. Checked before it's done | Pass. Tests for each rule; the dev demo for what's seen |
| VI. Calm, aligned, faithful | Pass once the pictures are approved. Nothing on the page is built before that |

Rechecked after the design: no change.

**A limit to accept**: someone who goes back to 1.7.0 shows a secret project in a group to guests, since 1.7.0 doesn't read notes
below the top ([research.md](./research.md), section 7). The release notes have to say it.

## Project Structure

### Documentation (this feature)

```text
specs/019-nested-projects/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    ├── http-and-page.md
    └── moves.md
```

### Source Code

```text
server/rules/src/
├── projects.rs            # which project a path is in; the tree
├── projects/moves.rs      # new: following what moved
├── view/projects.rs       # hidden or not, `deep`
├── view/guest.rs          # what a guest gets
├── shop.rs                # places, renames by path
├── prints.rs, usage.rs    # follow; `project` on a line
└── settings.rs            # move_projects
server/printshop/src/
├── folder.rs              # projects at any depth, groups, too deep
├── projects.rs            # new and move with a group; following in a scan
├── files.rs               # places.json
└── page.rs                # addresses with several names
web/src/
├── projects/groups.ts     # new: groups, order, places, addresses (tested)
├── projects/              # group drawer and card, list, choosing by typing, place on cards
├── lib/dialog.svelte.ts, lib/back.ts, lib/address.ts   # cards on top of cards
├── shell/Settings.svelte
└── demo/                  # projects in groups, two with one name
PRINTSHOP.md, README.md
```

**Structure Decision**: the layout that's there. Rules in `rules/`, files in `printshop/`, one page component for each new thing.

## Order of work

1. **Pictures** of a group on the cart, its card, the list and choosing by typing. Approved before any page code.
2. **Stories 1 and 2 together**: projects at any depth, and hidden whatever is around them. Neither ships without the other.
3. **Story 4**: following moves. It comes before groups on the page, since sorting folders is the first thing an owner will do.
4. **Story 3**: groups on the tab, cards on cards, addresses.
5. **Stories 5 to 7**: search with places, the list, choosing by typing.
6. **Story 8**: moving on the page.

Server stories 1, 2 and 4 have nothing to see on a flat library and can be built while the pictures are looked at.

The manual's rules for working on a print project change with this: a `project.json` goes in the project's own folder, since one in a
folder inside it makes that folder a project.

## Complexity Tracking

No departures from the constitution.

## Pictures

[mockups](mockups/) has the parts the pictures were made from, on the demo's made-up projects. They're not the page's code.
A group is one drawer front with up to three of its projects' models behind it, chosen over three small drawers in one place.
After trying it: no border around its label, and its card has a plain grid of pictures and names instead of a second cart. The
list and choosing by typing are as pictured.
