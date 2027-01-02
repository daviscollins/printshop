# Research: Projects in Folders of Folders

Paths are in the repository. "The pull request" is [pull request 5](https://github.com/daviscollins/printshop/pull/5), written for the Python
server.

## 1. Which folders are projects

**Decision**: the pull request's rule. A folder that isn't part of a project is a project when it holds a model, has a
has a part folder in it, has no folders in it, or has a `project.json` that says something about the folder itself
(anything besides `files`) or can't be read, as when it's only an iCloud placeholder. Anything else is a group. Inside a
project, a folder with its own `project.json` is a project too. Part folders, compared without capitals: `3mf`, `files`,
`images`, `photos`, `pictures`, `renders`, `step`, `stl`, `stls`.

**Rationale**: it's FR-001 to FR-003 as written, and the list covers how Printables and Thingiverse pack a download.

**Alternatives**: adding `models` to the list. Left out: it's as likely to be a group's name, and a downloaded model with only a
`models` folder still shows, as a group of one project.

## 2. How deep

**Decision**: today's limits stay: 6 names to a file, 3 folders inside a project. So a project sits at most 5 folders down. A
folder that isn't read and has a model anywhere in it is named on the tab, for the owner.

## 3. What a project is known by

**Decision**: its path from 3D Prints, such as `Gifts/For Leo/Hilda`. The server sends only that. The page takes the name and the
group from it.

Every place that splits a path at its first `/` (`split_path`) has to ask which project the path is in instead: the longest
project that it starts with. `saves.json` and the prints matched by hand already hold whole paths, so neither file changes.

## 4. Groups

**Decision**: the server knows nothing about groups. The page makes them from the projects it was sent: a group is every folder
that a project's path goes through.

**Rationale**: an empty folder is a project, so there's no group without one. What a guest gets is already filtered, so a group with
nothing for them doesn't exist on their page, and its count and place in the order come only from what they see (FR-010, FR-016).
Nothing new has to be hidden.

**Alternatives**: a list of groups from the server. It would be a second thing to filter for guests, with nothing in it that the
paths don't say.

## 5. Following folders that move

Earlier saves (`saves.json`) and prints matched by hand (`prints.json`) are the only things kept by path. Everything else is in
`project.json`, which travels with the folder.

Today's rule (`Copies::record`) moves the saves of a file when a new path has the same contents as a path that's gone. That isn't
enough: it does nothing for hand-matched prints, for files without a copy (only in iCloud, or over 300 MB), or for a sync that
writes the new folder before removing the old one, and it can cross two projects with the same files.

**Decision**: a rule of its own, in `server/rules/src/projects/moves.rs`, over what's remembered and what's there now. It's spelled
out in [contracts/moves.md](./contracts/moves.md). It needs one new file, `data/places.json`.

**Alternatives**:

- An id written into every `project.json`. A copied folder would carry the same id, printshop would write into folders nothing was
  ever written about, and a `project.json` decides whether a folder is a project (section 1), so it would freeze folders as
  projects.
- Inode numbers. A sync makes new files, and whether they stay the same over OrbStack's shared folder after a restart isn't
  something to rely on.
- The pull request's `follow`, which takes the moves the saves found. It has the gaps above.

## 6. Keeping secrets

**Decision**: a project is hidden from guests when any of these is true. It's worked out once, in `view/projects.rs`, and what
guests get already goes by that one field.

1. Its own `project.json` says secret, or can't be read (as today).
2. A project that it's inside is hidden (FR-009).
3. It has no `project.json`, all its files were first seen after a hidden project's, and one of them is the same file. Once
   hidden this way it stays hidden until it has a `project.json`.

The third covers a sync that copies a secret project's models before its `project.json`. Turning the switch off on the page writes
a `project.json`, which then decides.

## 7. Going back to an older version

Nothing saved changes form, and 1.7.0 ignores `places.json`. But **1.7.0 doesn't read a `project.json` below the top**: after going
back, a secret project in a group shows to guests as part of its top folder. Old code can't be fixed, so the release notes say it:
before going back, mark the top folder secret, or remove guest links.

## 8. Speed

Measured on the Mac, release build, in Docker, with made-up projects in groups:

| Projects | Model files | Putting the view together | Sent to the page |
|---|---|---|---|
| 30 | 90 | 1.3 ms | 51 KB |
| 300 | 900 | 4 ms | 515 KB |
| 300 | 2,100 | 11 ms | 1.1 MB |
| 1,000 | 3,000 | 20 ms | 1.7 MB |

**Decision**: nothing to do in the server. The view is sent again only when it changed. A guest's request for a file or picture puts
the view together again (`files_out::asked`); at these sizes that's left as it is.

On the page, the cart makes every project's drawer and loads its picture, also for carts that aren't showing. It has to make only
the carts beside the one in view (SC-002). The list gives its lines `content-visibility: auto` and loads pictures when they're near.

Not measured: the page with 300 projects on a phone, and reading 2,000 files over the iCloud folder every 15 seconds. Both are in
[quickstart.md](./quickstart.md).

## 9. Addresses

**Decision**: `/projects/` and then each folder's name as it looks today (spaces and dashes as one dash), with `/` between:
`/projects/Gifts/For-Leo/Hilda`. Top projects keep their address (FR-013). `Gifts/Hilda` and `Gifts Hilda` differ by the `/`. Where
two folders side by side would get the same name in an address, the first by name keeps it and the others get `~2`, `~3`.

The numbers are counted from what this visitor can see, so they never show that something is hidden. `is_page` in `page.rs` has to
take any number of names after `projects/`.

## 10. Back and Close

The one dialog holds one card, and opening another replaces it. **Decision**: a card opened from a group's card goes on top of it,
with a history entry of its own, and Back and Close take off one. The dialog remembers each card's scroll position. A group named in
a card's place that is already underneath is gone back to, not opened again. Opened from a link, Close goes to the tab.

## 11. What's already there

- `/` goes to the search box of the open tab (`App.svelte`), which is FR-026.
- Search already reads the project's id, so a group's name finds everything in it once the id is a path.
- The pull request's changes to the page (names with their group, usage by project, the banner for folders too deep) carry over in
  substance. The server now sends less (section 3), so they're written against that.

## 12. Moving on the page

**Decision**: `group` in the request that edits a project, refused unless `move_projects` is on in `data/settings.json`. The folder
is moved with one rename, so it's all or nothing. It's refused when the target is a project or inside one, has something of that
name, or would put anything in the folder deeper than printshop reads.

A rename can replace an *empty* folder that appears in the instant between the check and the move. Nothing that holds anything can be
replaced.
