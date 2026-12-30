# Feature Specification: Projects in Nested Folders

**Feature Branch**: `016-nested-project-folders`

**Created**: 2026-12-30

**Status**: Draft

**Summary**: Projects can live in folders inside 3D Prints, which group them, and the Projects tab gains an index view
that scrolls through everything, and search that finds by place, so a library of hundreds of projects stays browsable.

## Background

Today each folder directly inside 3D Prints is one project, and anything deeper is flattened into it: a library sorted
as `3D Prints/Gifts 2026/For Leo/Hilda` becomes a single giant project "Gifts 2026" with invisible structure. The tab
also shows one cart of 9, 6 or 3 drawers at a time, reached only by turning carts one by one, so a few hundred
projects mean dozens of turns.

The manual's rule stands: there is no second level of navigation on a tab. Something with more to it is an object on
the page that opens as a big card with its own address, as project drawers do.

## Clarifications

### Session 2026-12-30

- Q: What becomes of a folder that holds both files and folders? → A: It's one project, as today, if one of the files
  is a model or a `project.json`, or if one of the folders is named like a part of a project (`files`, `images`,
  `stl`). Otherwise it's a group: a stray note or picture, or the file behind a folder's icon, must not turn a whole
  group into one project.
- Q: And a folder with its own `project.json` inside a project? → A: It stays a project of its own. What it says, such
  as that it's secret, always counts.
- Q: Do the carts keep their pages? → A: Yes. Groups keep the carts short, and the index is the way to scroll through
  everything. Carts that follow on scrolling would push Loose Files and Unmatched Prints below the last of dozens.
- Q: What does the top of the tab show? → A: In the carts, the groups and the projects that are directly in 3D Prints.
  In the index, every project at any depth. A search or a status filter looks through every project in both.
- Q: Is this for a hypothetical user? → A: No: the proposer's own library runs to hundreds of projects in
  sub-sub-folders. It is the owner's scale, not an imagined one (Constitution IV).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Every folder of files is a project (Priority: P1)

The owner's library is sorted into folders and sub-folders. Every folder that holds a model, at any depth, becomes a
project of its own, with the notes, status, favorite, pieces, prints and saved file history a top-level project has
today. None is swallowed into the folder above it.

**Why this priority**: Without this, a nested library is unreadable: whole projects hide inside one drawer.

**Independent Test**: Point printshop at a library with projects two and three levels deep and open each one.

**Acceptance Scenarios**:

1. **Given** `3D Prints/Gifts 2026/For Leo/Hilda` with model files in Hilda, **When** the Projects tab is shown,
   **Then** Hilda is a project of its own, and Gifts 2026 and For Leo are not projects with Hilda's files inside.
2. **Given** a nested project, **When** its drawer is opened, **Then** it has everything a top-level project has.
3. **Given** a group with projects inside, one of them secret, **When** a note, a picture or a model is put directly
   in the group's folder, **Then** the secret project is still a project of its own and guests still see nothing of
   it.
4. **Given** filament used for a nested project, **When** usage is shown by project, **Then** it counts for that
   project, not for the group.
5. **Given** a library with no nesting, **When** the Projects tab is shown, **Then** every project looks and works as
   it does today.

---

### User Story 2 - A folder of projects is a group that opens (Priority: P2)

A folder that only holds other folders, apart from stray files, groups what's inside. Groups show on the Projects tab
as objects of their own and open as a big card with its own address, holding its projects' carts and the groups inside
it. A breadcrumb of the path walks back up, and each step of it has its own address.

**Why this priority**: Nesting without a way to walk it just moves the problem. This keeps the manual's rule: no
second level of navigation, an object that opens instead.

**Independent Test**: Open a group, a group inside it, and walk back up with the breadcrumb.

**Acceptance Scenarios**:

1. **Given** Gifts 2026 holding For Leo holding projects, **When** Gifts 2026 is opened, **Then** its card shows For
   Leo and the projects directly inside Gifts 2026.
2. **Given** that card, **When** For Leo is opened, **Then** the breadcrumb reads the path from 3D Prints down, and
   every step opens its own card at its own address.
3. **Given** a guest at the tab, **When** a group is opened, **Then** they see it and can change nothing.

---

### User Story 3 - Reorganizing folders loses nothing (Priority: P3)

The owner sorts folders in the Finder, moving and renaming projects and whole groups. Each project keeps its notes,
saved file history, print history and favorite; nothing has to be redone on the page.

**Why this priority**: The files are the truth (Constitution I). If reorganizing broke history, the owner could not
sort their library at all.

**Independent Test**: Move a project folder into a group in the Finder and check its card and print history.

**Acceptance Scenarios**:

1. **Given** a project with prints and saved file versions, **When** its folder is moved or renamed in the Finder,
   **Then** its notes, history, prints and favorite are still there under its new place.
2. **Given** a group with projects inside, **When** the group's folder is moved or renamed, **Then** the same holds
   for every project inside it.
3. **Given** a project moved by the page's own means, **When** the move finishes, **Then** the same holds.

---

### User Story 4 - An index for a large library (Priority: P4)

Beside the carts, the Projects tab offers an index: a compact list of projects with picture, name, group, status and
last printed, opening a project the same way a drawer does. The choice between carts and index is kept per browser,
like the other look preferences. The whole library is reached by scrolling, with no pages.

**Why this priority**: The carts are the pleasure of the tab; the index is what makes hundreds of projects practical.
Both are kept, and the owner picks.

**Independent Test**: Switch to the index, scroll far into a large library, and open a project from it.

**Acceptance Scenarios**:

1. **Given** hundreds of projects, **When** the index is shown, **Then** they are all reachable by scrolling, with no
   pages to turn.
2. **Given** the index, **When** a project is picked, **Then** it opens as its drawer does.
3. **Given** a chosen view, **When** the tab is left and come back to, **Then** the same view is showing.

---

### User Story 5 - Choosing from hundreds (Priority: P5)

Moving a loose file to a project, and saying which file a print was, are menus today that list every project, or every
model of every project. In a large library the owner types part of a name or a folder instead, and picks from what's
found.

**Why this priority**: The menus still work, but with hundreds of projects nobody finds anything in them.

**Independent Test**: In a large library, move a loose file to a nested project by typing part of its name.

**Acceptance Scenarios**:

1. **Given** hundreds of projects, **When** a loose file is moved, **Then** typing part of a project's name or folder
   narrows the choice to it.
2. **Given** an unmatched print, **When** its file is chosen, **Then** the same works for the files.
3. **Given** two projects with the same name, **When** both are found, **Then** the group beside each tells them
   apart.

---

### User Story 6 - Search that finds by place (Priority: P6)

Search already reads names, notes, pieces, files and filament. It also reads the folders a project sits in, so typing
a group's name finds every project in it, and a result says where the project sits. Search is reached from the
keyboard alone, and says how many projects it found.

**Why this priority**: With hundreds of projects, search is the real front door; by place is often all the owner
remembers.

**Independent Test**: Type a group's name, then a project's own name, and open one of the results.

**Acceptance Scenarios**:

1. **Given** projects inside Gifts 2026, **When** "gifts" is searched, **Then** they are all found.
2. **Given** results, **When** they are shown, **Then** how many projects were found is plain to see.
3. **Given** the tab anywhere, **When** search is called for from the keyboard, **Then** it is ready to type in.

### Edge Cases

- **A folder with both models and folders** stays one project, as today; its sub-folders are part of it, apart from
  one with a `project.json` of its own.
- **A folder with only `files` and `images` in it**, as model sites pack them, is one project.
- **Files in a group that aren't models** are left out, and change nothing about the group.
- **Two projects with the same folder name** in different groups both show, told apart by the group beside the name.
- **An empty folder**, or one with only files that aren't models, is a project, as today; a folder of only empty
  folders is a group of them.
- **Groups nested deeply** work to the depth of paths the server accepts today, and no further. The tab says which
  folders with models are deeper.
- **A group or project that is only in iCloud** is shown the way such a project is today, without blocking the rest.
- **Renaming while open**: a project or group card whose folder was renamed or moved in the Finder closes or follows
  gracefully, the way a deleted project's card does today.
- **Loose files** stay at the root of 3D Prints, and the loose-files and unmatched-prints sections stay at the top
  level only.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every folder under 3D Prints that holds a model or a `project.json`, or has no folders in it, at any
  depth the server accepts today, MUST be a project of its own, with the notes, status, favorite, pieces, prints and
  saved file history a top-level project has today.
- **FR-002**: Any other folder MUST NOT become one project, whatever files that aren't models are in it; it MUST group
  the projects and groups inside it, recursively. A folder with a sub-folder named like a part of a project is the
  exception: it's a project.
- **FR-003**: The sub-folders of a project MUST be part of it, as today, apart from one with a `project.json` of its
  own, which MUST stay a project. A secret project MUST stay hidden from guests whatever is put in the folders above
  it.
- **FR-004**: A project's identity MUST include where it sits in the folders, and its shown name MUST be its own
  folder's name, with its group near enough to tell same-named projects apart.
- **FR-005**: Groups MUST appear on the Projects tab as objects of their own that open as a big card with its own
  address, showing the projects and groups directly inside.
- **FR-006**: A breadcrumb of the open group's path MUST be shown, and every step of it MUST open its own card at its
  own address.
- **FR-007**: Moving or renaming a project folder, by the Finder or by the page, MUST keep its notes, saved file
  history, print history and favorite; the same MUST hold for every project inside a moved or renamed group.
- **FR-008**: The Projects tab MUST offer an index beside the carts: a compact list of projects, each with picture,
  name, group, status and last printed, opening a project the same way a drawer does.
- **FR-009**: The choice between carts and index MUST be kept per browser, with the other look preferences.
- **FR-010**: In the index, the whole library MUST be reachable by scrolling alone, whatever its size.
- **FR-011**: Choosing a project to move a file to, or the file a print was, MUST work by typing part of its name or
  folder.
- **FR-012**: Anything that moves in this feature MUST follow the motion settings, as the manual says.
- **FR-013**: Search MUST match a project's own text and the names of the folders it sits in, MUST say how many
  projects it found, and MUST be reachable from the keyboard alone.
- **FR-014**: The owner MUST be able to make a new project inside the open group, and a new group inside it.
- **FR-015**: Guests MUST see groups, index and search as the owner does, and change nothing.
- **FR-016**: With hundreds of projects in nested folders, the tab MUST open and follow changes as quickly as a small
  library does today.
- **FR-017**: Folders with models that are too deep to show MUST be named on the tab, for the owner only.
- **FR-018**: Filament used MUST be counted for the project itself, at any depth.
- **FR-019**: At the top of the tab, the carts MUST show the groups and projects directly in 3D Prints, and the index
  every project.
- **FR-020**: The demo MUST keep building, with made-up projects in nested folders.

### Key Entities

- **Project**: a folder that holds a model or a `project.json`, or has no folders in it. Its identity is its path from
  3D Prints down, not just its name; everything else about it is unchanged.
- **Group**: any other folder: one that holds folders. It has a path like a project's, shows as an object on the
  Projects tab, and opens to what is directly inside it. It owns no data of its own: it is the folder itself, as
  projects are.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With hundreds of projects in sub-sub-folders, every one shows as its own project in its group; none is
  swallowed into a folder above it.
- **SC-002**: From the top of the Projects tab, any project at any depth opens within three group-openings, or one
  search.
- **SC-003**: The last of 300 projects is reachable by scrolling alone in the index, with no pages turned.
- **SC-004**: A project folder moved or renamed in the Finder keeps its notes, saved file history, print history and
  favorite, with nothing to redo.
- **SC-005**: Typing any folder name in a project's path finds that project.
- **SC-006**: The owner approves the look of groups, the index and the choosing by typing on the dev demo before
  release, as the constitution's workflow says.

## Assumptions

- Groups nest as deeply as paths are accepted today; the limit does not grow.
- Loose files stay a root-level notion; nothing new is stored outside the folders themselves, and `project.json`
  keeps traveling inside its project's folder.
- The carts keep their pages and page buttons.
- Existing flat libraries look and work as today, apart from the new ways to browse. The one exception is a folder
  with no model directly in it and sub-folders that aren't named like parts: those sub-folders become its projects.
- Prints keep being matched to files by hand where the name alone doesn't say, as today; moving a folder does not
  unmatch them.
