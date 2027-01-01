# Checking it

## Automatic

```bash
server/check.sh
```

```bash
compare/run.py
```

```bash
cd web && npm run check && npm test
```

`compare/run.py` compares with the Python server, which knows no groups. With a flat library the only differences should be the
new fields (`hidden_by`, `deep`, `project` in usage, `move_projects`) and `places.json`, each listed in `compare/accepted.json`
with its reason.

## On the dev demo

From the `.claude/worktrees/dev` worktree:

```bash
./dev-site.sh
```

At https://printshop-dev.local, with the demo's projects in groups:

1. The top has groups and projects; what's in a group isn't there too.
2. Go three groups deep to a project. Come back with Back, with the place on the card, and with Close.
3. Open a group's address in a new tab.
4. Press `/`, type a group's name, and see the number found and each result's place.
5. Switch to the list, scroll to the end, open and close a project, reload: still the list.
6. Move a loose file and match a print using only the keyboard.
7. Settings: nothing offers to move a project until it's turned on.
8. On a phone, the same.

## With a large library

A throwaway script writes 300 made-up projects, up to three groups deep, about 2,000 small models, into a temporary folder, and
`./preview.sh` or a test server reads it (never the real 3D Prints folder or data).

- SC-001: all 300 show, each in its group.
- SC-002: time until the Projects tab takes a click, against 30 projects, on the Mac and a phone: at most 0.5 s more.
- SC-003: change a file; it shows within 30 s.
- SC-005: move and rename 20 projects and 3 groups with `mv`, and compare notes, favorites, prints and saves before and after.
- SC-006: as a guest, with a secret project at every depth, look at the page and ask for its files by address.

## Afterwards

- The owner's own printshop: look that a flat library is as it was (SC-007). Change nothing.
- SC-009 needs the requester: ask for it in the release notes. Posting on the pull request is the owner's to do.
