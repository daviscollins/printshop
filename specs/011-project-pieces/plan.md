# Implementation Plan: Projects Made of Pieces

**Branch**: `011-project-pieces` (worked on in `next`) | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

`project.json` already holds what's needed: `part` says which piece a file belongs to, and `current` says which one is
marked. Neither changes, so nothing has to be converted. What changes is the guess made when `part` is missing, who may
set `current`, and the words. The new rule was tried as a script on the owner's folders and gives the pieces in the
spec's table. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python 3 (standard library), TypeScript 7, Svelte 5, CSS

**Primary Dependencies**: none new

**Storage**: `project.json` in each project's folder, with its fields as they are

**Testing**: `unittest` for the server, Vitest and `svelte-check` for the page, pictures on the demo

**Target Platform**: the printshop container; Safari first, then Chromium and Firefox

**Project Type**: web service and its page

**Performance Goals**: none new. Sorting compares the names in one project with each other, a few dozen at most.

**Constraints**: the look stays; updating writes nothing; page and server go out together

**Scale/Scope**: three server files, about ten page files, the demo, and three documents

## Constitution Check

*Checked before research and again after design: passes, without exceptions.*

| Principle | How |
|---|---|
| I. Files and history | Model files are never touched. Writes go through `edit_notes`, which keeps unknown fields. |
| II. Read-only toward the printer | Nothing is sent. |
| III. Closed by default | One new POST route, for the owner only by the check that covers every one. Guests get the same data as now, under new names, and `GuestFiles` is changed and tested with it. |
| IV. Small | No dependency and no new file format. Two routes' worth of choices become one. |
| V. Checked | Tests for the rule, the choices, the marks and what guests get. Looked at on the demo. |
| VI. Calm and faithful | Same rows, stamps and columns. Before and after pictures before anything lands. |

## Design

### 1. Sorting (US1): `app/printshop/model_names.py`

- `group(paths, recorded)` replaces `group(names)`, and returns the pieces with their names. The rule is in
  [data-model.md](./data-model.md#how-files-become-pieces).
- `VERSION_WORD` is split in two: marks that may differ between two names (version numbers, measurements, printers,
  materials), and words that only count after another file's whole name (`final`, `slow`, `supports` and so on). Bare
  numbers count as neither. The printers printshop supports are all in it, which the H3C and P3C aren't today.
- `version_label` becomes `file_label`: what's left of a file's name in its piece.

### 2. What the page gets (US1, US3, US4): `project_view.py`

- `parts` becomes `pieces`, and `versions` becomes `files`. "Part" also means a printer part here, so this ends a mix-up.
- `current` is true only for a marked file, never for one that printshop picked. The marked one comes first, and the
  rest are newest first.
- Each piece says which file stands for it (`front`), used by the drawer, the first 3D view and the row that opens first.
- `changes` comes with `than`, the label of the file it's compared with: the one before it by date, as now.
- `GuestFiles` reads the new names. It decides what guests may open, so its test comes first.

### 3. Choices (US2, US3): `projects.py`, `web.py`

- **`POST /api/project/piece`** puts a file in a piece, makes it one of its own, or renames a piece. See
  [contracts/project-pieces.md](./contracts/project-pieces.md).
- A choice records `part` for every file of the pieces it touches, not only the one that was clicked. Otherwise taking
  out the file that tied the others together would scatter them.
- `/api/project/file` no longer takes `part` or `siblings`. The server knows the piece, so it clears the other marks
  itself, and `current: false` takes a mark off.
- `carry_notes` leaves `part` and `current` behind when a file moves to another project.

### 4. The project page (US1 to US4)

- **`VersionRow.svelte` becomes `FileRow.svelte`**, and the types `ProjectPart` and `Version` become `Piece` and
  `ModelFile`. This rename goes in by itself, first, with nothing to see.
- **`ProjectCard.svelte`**: a piece with one file is only its row. One with several keeps today's heading, with "4 files"
  after its name. Single rows next to each other are 8 px apart like the rows inside a piece, so a set of pieces reads as
  one list.
- **In an open row**, "Part" (a text field) becomes "Piece" (a menu): the project's pieces by name, and "New piece". That's two clicks with no typing. It's left out when the project has only one file.
- **Renaming**: a piece's heading is a field that looks like text, as the project's name is. A piece with one file has a
  "Name" field in its open row.
- **The mark**: the teal outline and tag stay, and say "Print this one" where they said "Current". Its button in an open row
  is "Mark to print", or "Take the mark off".
- **Differences** are headed "Different from *file*", with "instead of" where it says "was".
- **`Stage.svelte`**: "Compare with another file". **`DrawerModel.svelte`**: "Follows the one to print".
- **`Drawer.svelte`** and the line under the project's name: "4 pieces", or "4 files" for a single piece.
- **Search, Favorites, `previews.ts` and assigning a print** follow the new names.

### 5. Demo and documents

- **`demo/server.ts`** answers the new route. **`demo/data.ts`**: the chess set shows several pieces. The headphone stand and
  the pot show several files in one piece. The labels are what the server would make.
- **`PRINTSHOP.md`**: the instructions for making a file say to always record `part` when it belongs to an existing
  piece. The grouping rule, the mark and the drawer are described anew. **`README.md`** and the demo's `Welcome.svelte`
  say pieces where they say versions of a model.
- The README's screenshots are retaken at the next release, not for this.

**Order**: the rename, then 1 with 2 and the page for US1, then US2. Those are shown together on the demo, since the
first makes more separate pieces and the second is how they're joined. Then US3, then US4, then the documents.

**Needs the owner's eye**: how a list of single pieces looks, where a single piece's name is edited, and the words "Print
this one".

## Project Structure

### Documentation (this feature)

```text
specs/011-project-pieces/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── contracts/project-pieces.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md        # made by /speckit-tasks
```

### Source Code

```text
app/printshop/{model_names,project_view,projects,web}.py
tests/{test_projects,test_web}.py
web/src/
├── types.ts
├── projects/FileRow.svelte                 # was VersionRow.svelte
├── projects/{ProjectCard,DrawerModel,Drawer,LooseCard,Projects,Favorites}.svelte
├── projects/{projects,search,previews,open.svelte}.ts, search.test.ts
├── viewer/Stage.svelte
├── demo/{data,server,server.test}.ts, Welcome.svelte
└── styles/projects.css
PRINTSHOP.md, README.md
```

**Structure Decision**: the change stays in the files that do this today.
