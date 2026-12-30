# Feature Specification: Projects in Nested Folders

**Feature Branch**: `016-nested-project-folders`

**Created**: 2026-12-30

**Status**: Draft

**Summary**: Projects can live in folders inside 3D Prints, which group them, and the Projects tab gains an index view,
carts that follow on scrolling and search that finds by place, so a library of hundreds of projects stays browsable.

## Background

Today each folder directly inside 3D Prints is one project, and anything deeper is flattened into it: a library sorted
as `3D Prints/Gifts 2026/For Leo/Hilda` becomes a single giant project "Gifts 2026" with invisible structure. The tab
also shows one cart of 9, 6 or 3 drawers at a time, reached only by turning carts one by one, so a few hundred projects
mean dozens of turns.

The manual's rule stands: there is no second level of navigation on a tab. Something with more to it is an object on
the page that opens as a big card with its own address, as project drawers do.

## Clarifications

### Session 2026-12-30

- Q: What becomes of a folder that holds both files and folders? → A: It stays one project, as today. A group is a
  folder that holds only folders.
- Q: Do the carts keep their pages? → A: No. Later carts follow on scrolling, and the index is the other way to browse.
- Q: Is this for a hypothetical user? → A: No: the proposer's own library runs to hundreds of projects in
  sub-sub-folders. It is the owner's scale, not an imagined one (Constitution IV).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Every folder of files is a project (Priority: P1)

The owner's library is sorted into folders and sub-folders. Every folder that holds files, at any depth, becomes a
project of its own, with the notes, status, favorite, pieces, prints and saved file history a top-level project has
today. None is swallowed into the folder above it.

**Why this priority**: Without this, a nested library is unreadable: whole projects hide inside one drawer.

**Independent Test**: Point printshop at a library with projects two and three levels deep and open each one.

**Acceptance Scenarios**:

1. **Given** `3D Prints/Gifts 2026/For Leo/Hilda` with model files in Hilda, **When** the Projects tab is shown,
   **Then** Hilda is a project of its own, and Gifts 2026 and For Leo are not projects with Hilda's files inside.
2. **Given** a nested project, **When** its drawer is opened, **Then** it has everything a top-level project has.
3. **Given** a library with no nesting, **When** the Projects tab is shown, **Then** every project looks and works as
   it does today.

---

### User Story 2 - A folder of projects is a group that opens (Priority: P2)

A folder that holds only folders groups what's inside. Groups show on the Projects tab as objects of their own and
open as a big card with its own address, holding its projects' carts and the groups inside it. A breadcrumb of the
path walks back up, and each step of it has its own address.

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

### User Story 5 - The carts follow on scrolling (Priority: P5)

In the cart view, turning to the next carts is not the only way: as the owner scrolls, further carts follow, until
the library ends. The roll-in keeps its character and follows the motion settings, as anything that moves must.

**Why this priority**: Dozens of turns for the last cart is the plainest pain of a large library, but the carts
themselves are the tab's identity and stay.

**Independent Test**: Scroll from the first cart to the last in a large library without touching a page button.

**Acceptance Scenarios**:

1. **Given** more projects than one cart holds, **When** the owner scrolls past the carts shown, **Then** further
   carts follow until the library ends.
2. **Given** reduced motion or no animations, **When** further carts follow, **Then** they arrive without the roll,
   as the page's motion settings say.
3. **Given** fewer projects than one cart holds, **When** the tab is shown, **Then** it looks as it does today.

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

- **A folder with both files and folders** stays one project, as today; its sub-folders are part of it. So a group
  holds projects, never loose files.
- **Two projects with the same folder name** in different groups both show, told apart by the group beside the name.
- **An empty folder** is a project with nothing in it, as today; a folder of only empty folders is a group of them.
- **Groups nested deeply** work to the depth of paths the server accepts today, and no further.
- **A group or project that is only in iCloud** is shown the way such a project is today, without blocking the rest.
- **Renaming while open**: a project or group card whose folder was renamed or moved in the Finder closes or follows
  gracefully, the way a deleted project's card does today.
- **Loose files** stay at the root of 3D Prints, and the loose-files and unmatched-prints sections stay at the top
  level only.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every folder under 3D Prints that holds files, at any depth the server accepts today, MUST be a project
  of its own, with the notes, status, favorite, pieces, prints and saved file history a top-level project has today.
- **FR-002**: A folder that holds only folders MUST NOT become one project; it MUST group the projects and groups
  inside it, recursively.
- **FR-003**: A folder that holds both files and folders MUST keep today's meaning: one project, its sub-folders part
  of it.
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
- **FR-010**: In either view, the whole library MUST be reachable by scrolling alone, whatever its size.
- **FR-011**: In the cart view, further carts MUST follow on scrolling, and the page buttons MUST NOT be needed to
  reach them.
- **FR-012**: Anything that moves in this feature MUST follow the motion settings, as the manual says.
- **FR-013**: Search MUST match a project's own text and the names of the folders it sits in, MUST say how many
  projects it found, and MUST be reachable from the keyboard alone.
- **FR-014**: The owner MUST be able to make a new project inside the open group, and a new group inside it.
- **FR-015**: Guests MUST see groups, index and search as the owner does, and change nothing.
- **FR-016**: With hundreds of projects in nested folders, the tab MUST open and follow changes as quickly as a small
  library does today.
- **FR-017**: The demo MUST keep building, with made-up projects in nested folders.

### Key Entities

- **Project**: a folder that holds files. Its identity is its path from 3D Prints down, not just its name; everything
  else about it is unchanged.
- **Group**: a folder that holds only folders. It has a path like a project's, shows as an object on the Projects tab,
  and opens to what is directly inside it. It owns no data of its own: it is the folder itself, as projects are.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With hundreds of projects in sub-sub-folders, every one shows as its own project in its group; none is
  swallowed into a folder above it.
- **SC-002**: From the top of the Projects tab, any project at any depth opens within three group-openings, or one
  search.
- **SC-003**: The last of 300 projects is reachable by scrolling alone, in either view, with no pages turned.
- **SC-004**: A project folder moved or renamed in the Finder keeps its notes, saved file history, print history and
  favorite, with nothing to redo.
- **SC-005**: Typing any folder name in a project's path finds that project.
- **SC-006**: The owner approves the look of groups, the index and the following carts on the dev demo before release,
  as the constitution's workflow says.

## Assumptions

- Groups nest as deeply as paths are accepted today; the limit does not grow.
- Loose files stay a root-level notion; nothing new is stored outside the folders themselves, and `project.json`
  keeps traveling inside its project's folder.
- The page buttons are replaced by carts following on scrolling; turning by hand can go too, where scrolling covers
  it.
- Existing flat libraries look and work exactly as today, apart from the new ways to browse.
- Prints keep being matched to files by hand where the name alone doesn't say, as today; moving a folder does not
  unmatch them.
