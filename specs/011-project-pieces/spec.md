# Feature Specification: Projects Made of Pieces

**Feature Branch**: `011-project-pieces`

**Created**: 2026-12-29

**Status**: Draft

**Input**: User description: "Something about the projects that just clicked for me that's not working is the fact that it treats each one as a "version" sometimes a project might be broken up into multiple files. we honestly probably need to take a step back and rethink how projects are tracked and displayed. The UI we have is good but how it is populated need to be spec'd out. one thing I like is how forgiving the current system is though, even though it tries to make sense out of the files as versions it doesn't really enforce that logic by restricting what is shown or anything but that maybe can explain the strange confusion I feel when I'm looking at the project screen"

"Each one" means each model file (.3mf, .stl and so on), as the owner confirmed.

## Clarifications

### Session 2026-12-29

- Q: What should a project be made of? → A: Pieces, with versions inside. A piece with one file is just one row, with
  no version wording. Only a piece with several files has others inside it.
- Q: What should printshop do when file names only hint that files belong together? → A: Group only when it's clear.
  Anything less certain stays a separate piece, and the owner can group it in a click or two.
- Q: How should files appear that aren't newer or older, just different, such as two sizes? → A: Together in one
  piece, in neutral wording. Nothing claims that one replaced another, and the owner can mark the one to print.

## Words used here

- **Model file**: one file that can hold a model, such as a 3MF, STL or STEP file.
- **Piece**: one thing the project needs or contains, such as a pot, a lid or a nameplate. It has one or more model
  files.
- **The one to print**: the file of a piece that the owner has marked as such.

## What is wrong today

Every model file is treated as a version of some part, and the part is guessed from the file's name. Seen in the
owner's projects on 2026-12-29, some under other names here:

| Project | What printshop makes of it | What it is |
| --- | --- | --- |
| Wall planter | Four parts, each a heading over a single version row that repeats its name | Four pieces |
| Floppy eggs | Three parts, some with "V5.1" in the part's name and some with it as the version | Three pieces |
| AMS dry pods | A part called "Bambu Lab AMS" with a version called "2 Pro Lattice Dry Pods V2.2…" | One piece with one file |
| Dog ornament | One part with seven versions, mixing two sizes, two materials and the original model | One piece in several sizes and setups |
| Display shelf | "final" and "regular" flag hexagons as versions 1 and 2 of each other | Not clear from the names |

The page also states things it can't know: that the newest file is "Current", and that a file has "Changed since the
version before" when the one before is only the previous by date.

What works, and stays: the look of the page, and that every file is shown and usable however it was sorted.

## User Scenarios & Testing *(mandatory)*

The stories are in the order they can be built. Each can land without the ones after it.

### User Story 1 - See what a project is made of (Priority: P1)

The owner opens a project and sees its pieces. A piece with one file is one row with its name. A piece with several
files has a heading, with its files under it.

**Why this priority**: this is the confusion the owner described. It helps even if nothing else is built.

**Independent Test**: open a project with four unrelated files, one with a single file, and one with a model and its
v2, and say what each is made of without reading file names.

**Acceptance Scenarios**:

1. **Given** a project of four unrelated model files, **When** it's opened, **Then** it shows four rows, one for each
   piece, with each name written once and the word "version" nowhere.
2. **Given** `floppy_hexagon_P2S` and `floppy_hexagon_P2S_v2`, **When** the project is opened, **Then** it shows one
   piece with two files.
3. **Given** `shelf_flag_hexagons_final` and `shelf_flag_hexagons_regular`, and nothing recorded about them,
   **When** the project is opened, **Then** they are two pieces.
4. **Given** a piece with one file, **When** its row is shown, **Then** its name is the file's whole name, tidied, with
   no words cut off or moved to another line.
5. **Given** a project with four pieces, **When** its drawer is shown, **Then** the label says "4 pieces". For one
   piece with four files it says "4 files".
6. **Given** any project, **When** it's opened, **Then** every model file in its folder is there, and can be opened,
   rated, noted, viewed in 3D and downloaded as today.

---

### User Story 2 - Put files together or apart (Priority: P1)

printshop got it wrong, or couldn't tell. The owner puts a file in another piece, or makes it a piece of its own, and
it stays that way.

**Why this priority**: grouping only when it's clear means that some files that belong together start apart. Without
an easy way to fix that, the first story trades one annoyance for another.

**Independent Test**: group two separate files, split them again, reload, and add another file. Check that both
choices hold.

**Acceptance Scenarios**:

1. **Given** two separate pieces, **When** the owner chooses the other piece for one of them, **Then** they become one
   piece, in at most two clicks from the open row and without typing.
2. **Given** a piece with several files, **When** the owner makes one of them its own piece, **Then** it is one, even if
   its name says plainly that it belongs with the others.
3. **Given** a piece, **When** the owner renames it, **Then** all its files stay together under the new name, and no
   file in the folder is renamed.
4. **Given** a choice made by hand, **When** files are added, changed or removed, **Then** the choice holds.
5. **Given** a choice just made, **When** the owner changes their mind, **Then** they can go back just as easily.

---

### User Story 3 - Know which file to print (Priority: P2)

A piece has several files. The owner marks the one to print, and sees it at a glance next time.

**Why this priority**: it replaces today's "Current", which printshop puts on a file by itself. The project page can
be read without it.

**Independent Test**: mark a file that isn't the newest, reload, and check the piece, the drawer and the 3D view.

**Acceptance Scenarios**:

1. **Given** a piece with several files, **When** the owner marks one to print, **Then** it comes first in its piece and
   says so, and no other file in that piece does.
2. **Given** a piece where nothing is marked, **When** it's shown, **Then** no file claims to be the one to print, and
   its files are listed newest first.
3. **Given** a marked file, **When** a newer file joins the piece, **Then** the mark stays where the owner put it.
4. **Given** a marked file, **When** the owner takes the mark off, **Then** the piece has none.
5. **Given** a piece with one file, **When** it's shown, **Then** there's no mark and nothing asks for one.

---

### User Story 4 - Compare without being told a story (Priority: P3)

The owner looks at what differs between two files of a piece. The page says which two it's comparing, and doesn't
claim that one came from the other.

**Why this priority**: the information is already there. What's wrong is only how it's put.

**Independent Test**: in a piece with two sizes, open one file and check that its differences name the other file.

**Acceptance Scenarios**:

1. **Given** a file with differences from an earlier one in its piece, **When** it's opened, **Then** they are headed
   with the name of the file it's compared with.
2. **Given** a piece with several files, **When** the owner compares in 3D, **Then** they can choose any other drawable
   file of that piece, as today.
3. **Given** a piece with one file, **When** it's opened, **Then** no differences or comparison are offered.

### Edge Cases

- A project with no model files, or only pictures: it looks as it does today.
- The same model as a 3MF and an STL: one piece with two files, told apart by the kind of file.
- Two files with the same name in different subfolders: separate pieces, told apart by their folder.
- Names that differ only by a bare number, such as `chair 1` and `chair 2`: separate pieces, since they could be either.
- `lamp` and `lamp_base`: separate pieces, though one name starts with the other.
- A file that ties two groups together arrives, or is removed: only files with no choice recorded may move.
- Two pieces that each have a mark are put together: the newer marked file keeps it, and the owner can change it.
- A marked file is moved to a piece that has a mark: that piece's own mark stays.
- Two pieces given the same name, whatever the capitals: they become one piece.
- A file is moved to another project: its place in a piece and its mark belonged to the old project, and don't come along.
  Its note, rating and favorite mark do.
- A failed print doesn't move a mark. The rating is shown beside it.
- One 3MF with several plates or objects: one file, showing its plates as today. It isn't split into pieces.
- A project printing now, or a favorite opened from the Favorites section: it opens at that file, in its piece.
- `project.json` can't be read or written: pieces come from the names alone, the page says what's wrong as today, and
  a choice that wasn't saved doesn't look saved.
- A file still in iCloud: sorted by its name like any other.
- Guests see the same pieces, marks and names, and can change none of them.

## Requirements *(mandatory)*

### Functional Requirements

**Pieces**

- **FR-001**: A project MUST be shown as a list of pieces, and every model file in it MUST belong to exactly one.
- **FR-002**: Every model file MUST be shown and stay fully usable whatever piece it's in. Sorting MUST NOT hide,
  disable or refuse anything.
- **FR-003**: A piece with one file MUST be a single row with its name once, without a heading over it.
- **FR-004**: A piece with several files MUST show its name, how many files it has, and all of them, without another
  click.
- **FR-005**: The name of a piece with one file MUST be the file's whole name, without its ending and with separators
  as spaces. Several files MUST be named after the words they share. A name given by the owner MUST win over both.
- **FR-006**: The page MUST NOT call files versions, or say that one is older, replaced or current, on the strength of
  names or dates alone. Dates themselves are shown as today.
- **FR-007**: Drawers and the project's own heading MUST count pieces when there are several, and otherwise files.
- **FR-008**: Pieces MUST be in order of their latest change, newest first, as parts are today.

**Sorting files by name**

- **FR-009**: Without a recorded choice, two files MUST be put together only when one of these holds:
  - their names are the same once version numbers (`v2`, `V5.1`), measurements with a unit (`110mm`), printer models
    and materials are taken off the end;
  - one file's whole name is the start of the other's, and everything after it is one of those or a word for a revision
    or setup, such as `final`, `fixed`, `copy`, `redesign`, `slow` or `supports`.
- **FR-010**: In every other case files MUST stay separate. When in doubt, a separate piece is the right answer.
- **FR-011**: The same files and recorded choices MUST always give the same pieces, whatever order files arrived in.

**Choices by hand**

- **FR-012**: The owner MUST be able to put a file in another piece of the project, make it a piece of its own, and
  rename a piece.
- **FR-013**: A recorded choice MUST win over names, and MUST hold until the owner changes it.
- **FR-014**: Choices MUST be kept in the project's `project.json`, readable and editable by hand, as today. Part names
  already recorded there MUST be honored without any step by the owner.
- **FR-015**: printshop MUST NOT rename, move or delete model files to sort them, and MUST NOT write a guess into
  `project.json` as if it were a choice.

**The one to print**

- **FR-016**: The owner MUST be able to mark one file of a piece with several as the one to print, and take the mark
  off. printshop MUST NOT mark one by itself.
- **FR-017**: Files marked as current today MUST appear as the one to print.
- **FR-018**: Where one file has to stand for a piece, as in the drawer or the first 3D view, it MUST be the marked one,
  or else the newest not rated as failed. A model chosen for the drawer by hand still wins there.

**Comparing**

- **FR-019**: Differences between files MUST name the file compared with, and only files of one piece are compared.

**Around it**

- **FR-020**: The page's look MUST stay: rows, ratings, 3D view, columns and colors. This changes what fills them.
- **FR-021**: Ratings, notes, favorites, print history, earlier saves, search and links to a file MUST keep working and
  stay with their file when it changes piece.
- **FR-022**: Everywhere else that speaks of versions of a model, such as matching a print to a file, Favorites, the
  demo and the manual, MUST use the same words as the project page.
- **FR-023**: The manual's instructions for making files MUST say to record the piece in `project.json` whenever a new
  file belongs to an existing piece, so that files made by Claude don't depend on their names.
- **FR-024**: What guests may see and do MUST NOT change.

### Key Entities

- **Project**: a folder. It has pieces, pictures, other files, notes and a status.
- **Piece**: a name, one or more model files, and at most one of them marked to print. It exists only through its
  files: with the last one gone, so is the piece.
- **Model file**: belongs to one project and one piece, by the owner's choice or by its name. Has its own note, rating,
  favorite mark, prints and earlier saves.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the owner's projects as they were on 2026-12-29, no two files that are different things share a piece,
  and at most two groupings by hand are needed: the dog ornament's "small ears", and the flag hexagons if the owner wants them
  together.
- **SC-002**: Those projects give the pieces in the table below.
- **SC-003**: Every model file, note, rating, favorite and print shown before is shown after, checked against a list
  made beforehand, for the owner and for guests.
- **SC-004**: Putting two files together, or apart, takes at most two clicks from an open row and no typing.
- **SC-005**: The word "version" appears nowhere on the project page for model files.
- **SC-006**: Updating changes no file in the projects folder.
- **SC-007**: The owner opens a project of several pieces and one with several files of a piece on the demo, and says
  that what they're looking at is clear.

| Project | Pieces expected before any grouping by hand |
| --- | --- |
| Wall planter | 4, one file each |
| Floppy eggs | 3, one file each |
| Translucent mini planter | 2, one file each |
| Floppy hexagon | 1 with 2 files |
| Toothpaste roller | 1 with 4 files |
| Dog ornament | 1 with 6 files, counting the original recorded by hand, and "small ears" on its own |
| Display shelf | 5: the display with 2 files, and the nameplate, cell and both flag hexagons with one each |

## Assumptions

- The stories can land one at a time in the order given. The first two belong in the same release, since the first
  makes more separate pieces and the second is how they're put together.
- A piece says nothing about how many copies are needed or whether the project is complete. Tracking progress, such as
  "3 of 5 printed", is out of scope and could build on pieces later.
- Loose files outside a project stay as they are, each on its own.
- Pieces aren't put inside other pieces, and can't be put in an order by hand.
- "Earlier saves of this file" stays as it is. Those really are earlier states of one file.
- An update may sort some files differently from today. Nothing is lost by it, and a choice puts it back.
- How the controls for grouping and marking look is settled with before and after pictures on the demo, before anything
  lands.
- The demo needs a project of several pieces and one piece with several files, made up like the rest of its data.
