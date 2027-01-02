# Feature Specification: Projects in Folders of Folders

**Feature Branch**: `019-nested-projects`

**Created**: 2027-01-01

**Status**: Draft. To be built once the Rust server's trial is over and it has been released.

**Requested in**: [pull request 5](https://github.com/daviscollins/printshop/pull/5) by @loranger, which has its own
spec and changes to the server. This spec starts from it. The differences are at the end.

**Summary**: Projects can be sorted into folders inside 3D Prints, which show as groups, and a library of hundreds of
projects can be browsed and searched.

## Background

Today every folder directly inside 3D Prints is one project, and everything under it is part of that project. Someone who
sorts models as `3D Prints/Gifts/For Leo/Hilda` sees one project called "Gifts" with every model of every gift in it. The
request comes from a library of almost 700 model files that was sorted this way before printshop was installed.

The Projects tab was made for a few dozen projects. It shows at most 9 at a time and turns one cart after another, so some
hundreds take dozens of turns. Moving a loose file, or saying which file a print was, means finding it in a menu that lists
everything.

Most owners have a flat folder and never notice any of this. For them nothing should change.

## Clarifications

### Session 2027-01-01

- Q: What is a folder that holds a model and also project folders? → A: One project, as today, so a project that has models
  directly in its folder never splits up. The folders inside are part of it until the models are moved.
- Q: Is a scrolling list of every project part of this? → A: Yes, beside the carts. Each browser chooses, and the carts are where
  it starts.
- Q: Can a project be moved to another group on the page? → A: Yes, if the owner turns it on in Settings. It's off at first, and
  then folders are only moved outside printshop.

## Words used here

- **Project**: a folder that printshop shows as one thing, with its notes, pieces, prints and pictures.
- **Group**: a folder that holds projects or other groups, and isn't a project itself.
- **Top**: what's directly in 3D Prints.
- **Place**: the groups a project sits in, from the top down, such as "Gifts, For Leo".
- **Part folder**: a folder named like something a project is made of, such as `files`, `images` or `stl`. Model sites pack
  their downloads this way.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Every project shows as itself (Priority: P1)

The owner's models are sorted into folders and sub-folders. Each project in there shows as a project of its own, with all
that a project at the top has, and none is swallowed by the folder above it.

**Why this priority**: without it, a sorted library can't be used at all. The rest builds on it.

**Independent Test**: give printshop a made-up library with projects one, two and three groups deep. Open each one, mark it,
write notes, print from it, and compare with a project at the top.

**Acceptance Scenarios**:

1. **Given** `Gifts/For Leo/Hilda` with models in Hilda, **When** the library is read, **Then** Hilda is a project, and Gifts
   and For Leo are groups.
2. **Given** a project in a group, **When** it's opened, **Then** its status, notes, favorite, pieces, pictures, prints,
   earlier saves and secrecy work as they do at the top.
3. **Given** a downloaded model with only `files` and `images` in it, **When** the library is read, **Then** it's one project.
4. **Given** two projects called Hilda in different groups, **When** either is named anywhere on the page, **Then** it's clear
   which one it is.
5. **Given** a print from a project in a group, **When** usage is shown by project, **Then** the filament counts for that project.
6. **Given** a library where every model is directly in its project's folder, **When** printshop is updated, **Then** every
   project looks and works as before.

---

### User Story 2 - Nothing secret gets out (Priority: P1)

The owner has a secret project inside a group. However the folders around it are arranged, guests see nothing of it: not its
files, its name, or that it's there.

**Why this priority**: whether a project is secret used to depend on one folder. With groups, something put in a folder above
could change what counts as a project, and show what was hidden. Story 1 isn't released without this.

**Independent Test**: as a guest, look at made-up libraries with a secret project at every depth. Put models, notes and
pictures in each folder above and below it, and look again.

**Acceptance Scenarios**:

1. **Given** a secret project in a group, **When** a model, a picture or a `project.json` is put in any folder above it,
   **Then** guests still see nothing of it, also when they ask for its files directly.
2. **Given** a group with only secret projects, **When** a guest looks at the tab, **Then** the group isn't there.
3. **Given** a group with secret and other projects, **When** a guest opens it, **Then** any number shown counts only what
   they can see.
4. **Given** a project inside a secret project, **When** a guest looks for it, **Then** it's hidden too, whatever its own notes say.

---

### User Story 3 - Open a group (Priority: P2)

Groups are among the projects on the tab. The owner opens one, and it becomes a big card with what's in it, as a project does.
They go into a group inside it, open a project, and come back the way they went.

**Why this priority**: hundreds of projects side by side are no easier to use than one giant one. Groups make the owner's own
sorting visible.

**Independent Test**: go from the top to a project three groups deep and back with Back, with the path on the card, and with a
link opened in a new tab.

**Acceptance Scenarios**:

1. **Given** the top of the tab, **When** it's shown, **Then** it has the groups and projects directly in 3D Prints, and what's
   inside a group isn't there as well.
2. **Given** an open group, **When** the owner looks at it, **Then** they see the groups and projects directly inside it, and
   its place.
3. **Given** a project opened from a group, **When** it's closed, **Then** the owner is back in that group, where they left it.
4. **Given** a group's address, **When** it's opened in another tab or kept as a bookmark, **Then** it opens that group.
5. **Given** something in a group is printing, **When** the top is shown, **Then** the group comes first, as a printing project
   does today.
6. **Given** an open group, **When** the owner makes a new project from it, **Then** the project is made in that group.

---

### User Story 4 - Sort folders and lose nothing (Priority: P2)

The owner sorts their folders in the Finder, or another computer does and the change is synced. They move projects into groups,
and rename projects and groups. In printshop everything is in its new place, with nothing to redo.

**Why this priority**: owners with a flat folder can only start using groups by moving what they have.

**Independent Test**: note everything about a made-up library, move and rename projects and whole groups outside printshop,
and compare.

**Acceptance Scenarios**:

1. **Given** a project with notes, a favorite, prints and earlier saves, **When** its folder is moved or renamed, **Then** all of
   it is there in the new place.
2. **Given** prints the owner matched to a file by hand, **When** the folder around it is moved or renamed, **Then** they're still
   matched.
3. **Given** a group, **When** it's renamed or moved, **Then** the same is true for every project in it.
4. **Given** a sync that copies a folder to its new place before it removes the old one, **When** it's done, **Then** the same is
   true, and nothing shows twice.
5. **Given** the card of a project or group is open, **When** its folder is moved, **Then** the card follows it, or closes as it
   does today for a project that was deleted.

---

### User Story 5 - Find one among hundreds (Priority: P3)

The owner remembers a project's name, or only the group it's in, and types it. They see how many were found and where each one
is, and open it.

**Why this priority**: search is the shortest way to anything in a large library, and it mostly exists already.

**Independent Test**: in a made-up library of 300 projects, find one by name, one by group and one by a filament used in it.

**Acceptance Scenarios**:

1. **Given** projects in Gifts and in groups inside it, **When** "gifts" is typed, **Then** all of them are found.
2. **Given** a search or a status filter at the top, **When** there are results, **Then** they come from every depth, each with
   its place and with the number found.
3. **Given** the tab, **When** the owner presses a key for search, **Then** they can type at once.

---

### User Story 6 - Look through all of it (Priority: P3)

The owner doesn't know what they're looking for. They switch from the carts to a list of every project and scroll.

**Why this priority**: the carts are what the tab is for. The list is for when there are too many of them.

**Independent Test**: switch to the list with 300 made-up projects, scroll to the last one, open it, close it, reload the page.

**Acceptance Scenarios**:

1. **Given** the list, **When** the owner scrolls, **Then** they reach every project at any depth without turning a page.
2. **Given** the list, **When** a project is chosen and closed again, **Then** the list is where it was.
3. **Given** the list was chosen, **When** the owner comes back later in the same browser, **Then** it's still the list. Other
   browsers keep their own choice.

---

### User Story 7 - Choose by typing (Priority: P3)

The owner moves a loose file into a project, or says which file a print was. They type part of a name and pick from what's
found, instead of scrolling through a menu of everything.

**Why this priority**: it can still be done the old way, only slowly.

**Independent Test**: with 300 made-up projects, move a loose file into one in a group, and match a print to a file, using only
the keyboard.

**Acceptance Scenarios**:

1. **Given** a loose file, **When** part of a project's or group's name is typed, **Then** the matching projects are offered, each
   with its place.
2. **Given** an unmatched print, **When** part of a file's, project's or group's name is typed, **Then** the matching files are
   offered.
3. **Given** either, **When** nothing has been typed, **Then** the likeliest ones are offered, and New project or None of these
   is as close as it is today.

---

### User Story 8 - Move a project on the page (Priority: P4)

An owner who wants to sort from the page, for example on a phone, turns that on in Settings. A project's dialog then offers the
group it's in, and choosing another moves its folder there.

**Why this priority**: folders can always be moved outside printshop. This moves the owner's files, so it's a choice.

**Independent Test**: check that nothing offers it at first. Turn it on, move a made-up project into a group, into a new one and
back to the top, and compare everything about it.

**Acceptance Scenarios**:

1. **Given** a new or updated printshop, **When** the owner opens a project's dialog, **Then** there's nothing to move it with.
2. **Given** the setting is on, **When** the owner chooses another group and saves, **Then** the whole folder is there, and the
   project has all it had before.
3. **Given** the setting is on, **When** the group already has something with that name, **Then** the owner is told, and nothing is
   moved.
4. **Given** the setting is turned off again, **When** the owner looks at projects that were moved, **Then** they stay where they
   are.

### Edge Cases

- **A folder holds models and also folders with models**: it's one project, and the folders are part of it. One that has its own
  `project.json` still is a project by itself. Moving the models out makes the folder a group.
- **A group gets a stray note, picture or PDF**: it stays a group. The file is left out of the page, as nothing is lost by it.
- **A folder has only sub-folders, and none of them is a part folder**, such as one project sorted into `v1` and `v2`: today that's
  one project. If something was written about the project as a whole, it stays one. Otherwise it
  becomes a group of them, and what was written about its files goes to the projects they're now in. Nobody has to touch a
  `project.json`.
- **An empty folder** is a project, as today. So an empty group can't exist: a folder becomes a group when something is put in it.
- **The last project is moved out of a group**: the empty folder that's left shows as a project, as an empty folder does today.
  printshop doesn't remove it.
- **Two projects have the same files in them**, and both are moved at once: each keeps its own notes and prints, and neither
  gets the other's.
- **A model is too large for printshop to keep earlier saves of**, or is only in iCloud: its prints follow it all the same when
  its folder is moved.
- **Places that differ only by spaces, dashes or capitals**, such as `Gifts/Hilda` and `Gifts Hilda`: each has an address of its own.
- **Folders deeper than printshop reads**: the owner is told which ones with models in them aren't shown.
- **A folder in a group can't be read**, or is still coming from iCloud: it says so where such a project does today, and the rest
  of the library shows.
- **Links in the file system** are skipped, as today, so nothing outside 3D Prints can be reached and nothing goes in circles.
- **The MakerWorld collection "Ideas"** goes on adding projects at the top. One that was moved into a group isn't added again.
- **The owner goes back to the version before this one**: it shows the top folders as single projects again, and nothing is lost
  when they update once more.

## Requirements *(mandatory)*

### Functional Requirements

**What is a project**

- **FR-001**: A folder at any depth that printshop reads MUST be a project if it isn't part of another one and any of these is
  true: it holds a model, it has a part folder in it, it has no folders in it, or its `project.json` says something about the
  folder itself, such as notes, a status or secrecy, or can't be read.
- **FR-002**: Any other folder MUST be a group. Files in it that aren't models MUST NOT change that.
- **FR-003**: Folders inside a project MUST be part of it, as today, except one that has its own `project.json`, which MUST be a
  project of its own.
- **FR-003a**: When a folder is a group, what its `project.json` says about files MUST be moved to the projects they're in.
- **FR-004**: A project in a group MUST have everything that a project at the top has.
- **FR-005**: Two projects MUST be able to have the same name in different groups. Wherever one of them is named, its place MUST
  be shown with it.
- **FR-006**: The depth that printshop reads MUST NOT be less than it is today. Folders with models that are deeper MUST be named
  on the tab, for the owner only.
- **FR-007**: Filament, prints and hours MUST count for the project itself, never for its group.

**Secret projects**

- **FR-008**: A secret project MUST stay hidden from guests whatever is added, moved or renamed in the folders around it. In doubt
  a folder MUST be hidden.
- **FR-009**: Everything inside a secret project MUST be hidden with it, including a project of its own inside it.
- **FR-010**: Guests MUST NOT see a group that has nothing in it for them, and no name, number, order, search result or address MUST
  tell them that something is hidden.

**Groups on the tab**

- **FR-011**: The top of the tab MUST show the groups and projects directly in 3D Prints. A group MUST open as a big card with what
  is directly inside it, and groups inside it MUST open the same way.
- **FR-012**: An open group MUST show its place, and every group named in that place MUST open with one click.
- **FR-013**: Every group and project MUST have its own address, which no other has. Addresses of projects at the top MUST stay as
  they are, so old links work.
- **FR-014**: Back and Close MUST return to where something was opened from, in the same place in it.
- **FR-015**: A group MUST be told from a project at a glance, without opening it, and MUST say how many projects are in it.
- **FR-016**: Groups and projects MUST be in one order, the one projects have today. A group takes the place its foremost project
  would have.
- **FR-017**: New project MUST start in the group that's open, and MUST let the owner choose another group, name a new one, or
  choose the top.
- **FR-017a**: A project with more than one piece, or with folders of models, MUST offer the owner **Convert to group**: a
  project for each such folder and for each other piece. It MUST show them first, move nothing until the owner agrees, copy
  what's written about the project to each, and keep what FR-020 lists. Pictures and other files go with one of them.
- **FR-018**: A group MUST have nothing to fill in: no status, notes or settings. It's only the folder.
- **FR-019**: Loose Files and Unmatched Prints MUST stay at the top only.

**Moving and renaming**

- **FR-020**: When a project or group is moved or renamed outside printshop, each project in it MUST keep its notes, status,
  favorites, secrecy, pieces, pictures, earlier saves and prints, including those matched by hand.
- **FR-021**: The same MUST be true when the new folder appears before the old one is gone, or the other way round, as happens
  with a sync.
- **FR-022**: Renaming a project on the page MUST rename it where it is, and keep the same things.
- **FR-023**: printshop MUST NOT move, rename or delete a folder unless the owner asked for that change on the page.

**Finding**

- **FR-024**: Search MUST also look at a project's place, MUST cover every depth wherever it's started, and MUST say how many
  projects it found.
- **FR-025**: A status filter MUST show projects from every depth, and its numbers MUST count them all.
- **FR-026**: Search MUST be reachable with the keyboard alone, without getting in the way of typing elsewhere.
- **FR-027**: The tab MUST offer a list of all projects beside the carts, reached by scrolling alone. Each line has the picture,
  name, place, status and last print. Each browser keeps its own choice, and the carts are where it starts.
- **FR-028**: Choosing a project for a file, or a file for a print, MUST work by typing part of a name or place, with the mouse,
  by touch and with the keyboard alone.

**All of it**

- **FR-029**: Owners without groups MUST NOT see anything about groups, apart from the choice of one in New project and the setting
  for moving projects.
- **FR-030**: Guests MUST be able to open, search and list what they may see, and change nothing.
- **FR-031**: Anything that moves MUST follow the motion settings.
- **FR-032**: The demo MUST have made-up projects in groups, including two with the same name.

**Moving on the page**

- **FR-033**: Settings MUST let the owner turn on moving projects between groups. It MUST be off until they do, also after an
  update, and it counts for the whole printshop, not for one browser. While it's off, a request to move one MUST be refused.
- **FR-034**: With it on, a project's dialog MUST offer the same choice of group as New project, including a new one and the top.
- **FR-035**: Moving MUST take the whole folder or nothing, and keep what FR-020 lists. It MUST NOT replace or merge with anything
  that's there, or move a project into another project, or deeper than printshop reads.

### Key Entities

- **Project**: as today, but known by its place and name together instead of its name alone.
- **Group**: a folder that holds projects or groups. printshop saves nothing about it.
- **Print matched by hand**: says which file it was. Now it follows that file when the folders around it change.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a made-up library of 300 projects up to three groups deep, all 300 show as themselves, in the right group.
- **SC-002**: With that library, the tab can be used at most half a second later than with 30 projects, on a computer and a phone.
- **SC-003**: A file changed in that library shows on the page within 30 seconds.
- **SC-004**: The owner gets from the top to any of the 300 by opening at most three groups, or by typing its name and 1 click.
- **SC-005**: After moving and renaming 20 projects and 3 groups outside printshop, a comparison with before finds no lost note,
  favorite, print or earlier save.
- **SC-006**: As a guest, no arrangement of folders tried in story 2 shows a name, number, picture or file of a secret project.
- **SC-007**: For a flat library, the carts and every project look the same before and after the update.
- **SC-008**: Matching a print to one of 2,000 files takes under 10 seconds.
- **SC-009**: The requester says that their own library shows as they sorted it.

## Assumptions

- Nothing is built until the Rust server has been released. Until then only fixes and documents go to `dev`.
- The server in the pull request was written for the Python server. Its rules and tests are the starting point, and the code is
  written again in Rust. Its changes to the page may be used as they are. Its author is credited in the release notes.
- Which names count as part folders is settled in the plan, starting from the pull request's: `3mf`, `files`, `images`, `photos`,
  `pictures`, `renders`, `step`, `stl` and `stls`.
- Groups nest as deep as paths may be today: five folders down to a project.
- The carts keep their pages.
- How a group, its card, the list and the choosing by typing look is decided from pictures while planning. There's no second row
  of navigation: a group is an object on the page that opens, as the manual says.
- Data files keep their form, apart from naming a project by its place.

### Out of scope

- Moving or renaming a group on the page.
- Sorting projects into groups automatically.
- Tags, or a project in two groups.
- Several folders for 3D Prints.
- Loose files inside a group.

### What differs from the pull request

- Secret projects are a story of their own, and cover groups, numbers and projects inside projects.
- A new, empty group can't be made by itself, since an empty folder is a project. New project can name a new group instead.
- Moves that a sync does in two steps, identical files in two projects, and files without an earlier save are covered.
- Addresses that would be the same for two places are kept apart.
- Projects can be moved on the page, if the owner turns that on.
