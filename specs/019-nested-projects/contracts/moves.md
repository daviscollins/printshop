# Contract: following what moved

A function of what was remembered and what's there now. It reads nothing and gives a list of moves, `from` → `to`. FR-020, FR-021.

## The same file

Two files are the same when both have a copy with the same contents, or, if either has none (only in iCloud, or too large), when
their names, sizes and times of change are all equal.

## What can move

A path can be followed when it has an entry in `places.json`, isn't there anymore, and something names it: earlier saves, or a print
matched by hand.

It can only go to a path that holds the same file and was first seen **later** than it. So a copy made in order to replace a file can
take over from it, and deleting a copy hands nothing to the original.

## Which goes where

Each path is given to one other path at most, and gets one at most.

1. Projects first. Each project that lost files is matched with the projects that have those files, by, in this order: the same
   `project.json` fingerprint, how many files match under the same name inside the project, how many match at all, and how many
   folder names the two paths share at the start and the end.
2. Then each file that's left, the same way.

## What a move does

- Its earlier saves go to `to`, joined with what's there, oldest first, each copy once.
- Prints matched by hand to `from` are matched to `to`.
- A file that was renamed or moved between two projects takes what's written about it along, as today (`carried`).
- Its entry leaves `places.json`. If it was hidden and `to` has no `project.json`, the project at `to` is recorded as hidden.

## Renaming and moving on the page

No guessing: everything that starts with the old path gets the new one, in `saves.json`, `prints.json` and `places.json`.

## The first run

Without `places.json`, what's there is written down and nothing else is followed, apart from today's rule for a new path whose
contents match a path that's gone. Files deleted long ago don't suddenly hand their saves to another file.

## Not followed

- A file that was renamed **and** changed before printshop looked, as today.
- Two folders that swap names. Their notes are right, since those travel; their earlier saves stay with the path.
- A file without a copy that a sync gave a new time of change.

Nothing in a folder that couldn't be opened counts as gone.

## Cases that tests must cover

| Case | Expected |
|---|---|
| A project is moved, renamed, or both | Saves and matched prints are at the new path |
| A group is renamed or moved | The same for every project in it |
| New folder appears, old one goes a scan later | Followed when the old one goes; nothing shows twice |
| Old folder goes, new one appears a scan later | Followed when the new one appears |
| A folder arrives a file at a time | Each file follows |
| Two projects with the same files, different notes, moved at once | Neither gets the other's |
| The same with no notes at all | Decided by the shared folder names |
| A model too large to copy, with a matched print | The print follows |
| One of two identical projects is deleted | Nothing moves |
| A file is duplicated, then the original deleted | The duplicate takes over |
| First run, with old saves of deleted files | Nothing moves |
| A secret project's models arrive before its `project.json` | Guests see nothing of it at any point |
