# Implementation Plan: A Smoother Project Dialog and Better Favorite Marks

**Branch**: `010-project-dialog-polish` (worked on in `next`) | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

## Summary

The jump has a plain cause: the page unfolds versions with a CSS feature that Safari's engine doesn't have, so there a
version goes from 94 to 542 px in one frame. A small script will move the height instead, which a trial ran at 60 frames
a second in that engine. The dialog's top becomes a bar that stays, with Close in the corner. Favorites get one bookmark shape,
drawn as a cloth ribbon on drawers and Favorites cards. The buttons under a version become one main action, quieter ones, and
two switches. Measurements and rejected options are in [research.md](./research.md).

## Technical Context

**Language/Version**: TypeScript 7, Svelte 5, CSS

**Primary Dependencies**: none new

**Storage**: N/A. Favorites and the drawer's model are saved as they are now.

**Testing**: Vitest for the logic, `svelte-check`, a timing rig outside the repository in WebKit and Chromium, and pictures

**Target Platform**: Safari on Mac, iPhone and iPad first; Chromium and Firefox too

**Project Type**: web page. The server isn't touched.

**Performance Goals**: a version opens in 0.34 s (SC-003 allows 0.4), with no frame over 34 ms once the 3D view is up

**Constraints**: the look stays; every action stays; motion goes by `prefs`

**Scale/Scope**: about ten source files, two of them new, plus one test file

## Constitution Check

*Checked before research and again after design: passes, with one exception, which the owner
approved on 2026-12-28.*

| Principle | How |
|---|---|
| I. Files and history | Same requests as now, nothing new is written. |
| II. Read-only toward the printer | Nothing is sent. |
| III. Closed by default | No new route or data. Guests get no bookmark to press and no switches, as now. The rig stays out of the repository. |
| IV. Small | No dependency. One helper for folding, one component for the shape. |
| V. Checked | Tests for the folding logic. Timed and looked at in WebKit as well as Chromium, since only WebKit showed the fault. |
| VI. Calm and faithful | The design is kept. Before and after pictures, then the owner tries it on the dev demo. **Exception**: folding animates `height`, see Complexity Tracking. |

## Design

### 1. Folding versions (US2)

- **`web/src/lib/fold.ts`** (new): opens and closes a `<details>` by animating the height of a wrapper around its contents, in
  0.34 s with a gentle start. A second click turns it around from the height it has. The end state is set before the animation
  is let go, or the full height flashes for one frame.
- **Reduced motion**: with `prefs.reduced` it opens at once. Today it moves even with "No animations", in browsers that can.
- **Holding the clicked row still**: closing a version near the end shortens the page, and the browser then scrolls. The
  dialog keeps the missing room below the content, and gives it back as the owner scrolls up. How much to keep is a pure
  function, so it can be tested.
- **`VersionRow.svelte`**: uses it. The state in `ProjectCard` changes at the click, and the arrow turns with it. A version that's
  open from the start, or opened by the browser's own search, is simply open.
- **`projects.css`**: the `::details-content` and `interpolate-size` rules go.

### 2. A top that stays (US1)

- **`web/src/projects/CardTop.svelte`** (new): picture, title, details, bookmark and Close, used by `ProjectCard` and `LooseCard`,
  which have near-identical copies today.
- The bar with the title, bookmark and Close is `position: sticky`, in the dialog's own paper, opaque. The picture and the line
  of details scroll away under it. Once they have, the title slides left to the content's edge (`translate`) and a hairline
  shows under the bar. An `IntersectionObserver` tells when.
- **Close** is a 40 px round button with a cross, named "Close" for screen readers. Its cross ends on the content's right
  edge, and the bookmark sits beside it at the same height. On a phone all three share the bar's one line.
- `scroll-padding-top` on the dialog, so a field that gets the focus isn't under the bar.
- Errors: `ErrorLine` is at the top of the right column and can be scrolled out of view. It moves into the bar's lower edge.
- `#pcover .mat` stays, since the picture flies there from the drawer.
- `UsageCard` borrows the `.ph` and `.phb` styles. It keeps its look; its Close moves to the same corner button.

### 3. The ribbon (US3, US5)

- **`web/src/projects/Bookmark.svelte`** (new, replacing `Ribbon.svelte`): the one shape, drawn as SVG in three forms: `outline`,
  `filled` and `cloth`. One gold, set once in `favorites.css`.
- **Cloth**: a strip over the top edge with a lit fold, a tail with soft vertical shading and a thin darker edge that holds
  against yellow models, and a shadow drawn as part of the picture. No filter while it moves, apart from the lamp's dimming, which
  works like the taped photo's.
- **`Drawer.svelte`**: the ribbon moves inside the front (`.ft`). Today it's beside it, so it hangs still while the front slides
  out from under it.
- **`Favorites.svelte`**: the same cloth over the card's top edge. **`VersionRow.svelte`**: `filled`, centered with the rating and
  the arrow. **`FavoriteButton.svelte`**: `outline` when off and `filled` when on, in the same size.

### 4. Actions under a version (US4)

| Now | Then |
|---|---|
| Open copy in Bambu Studio | The main button, where it's offered |
| Download | Quiet button; the main one where Bambu Studio isn't offered |
| Make current | Quiet button |
| Favorite | Switch, like "Secret" on the left |
| Show in drawer | Not under a version any more: "In the drawer" on the left, once for the project |

Which model is in the drawer is one choice for the project, so a switch under every version was the wrong shape for it (the owner
turned it down twice). "In the drawer", under the pictures on the left, has a small picture of each model with the one that shows
outlined. A click chooses another, and "Follow the current version" goes back to printshop picking the newest current one. It's
hidden for guests and when there's only one model (`DrawerModel.svelte`). The server didn't change.

### 5. Documents

**`PRINTSHOP.md`**: `height` for folding a version as a listed exception under "Pictures and speed", and why; one shape and
`cloth` under "Favorites"; the bar and Close where dialogs are described.

**Order**: 1, then 2, 3 and 4, each on the demo with pictures before the next. The ribbon and the actions are judged by eye, so
expect a round or two there.

## Project Structure

### Documentation (this feature)

```text
specs/010-project-dialog-polish/
├── spec.md
├── plan.md
├── research.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md        # made by /speckit-tasks
```

No `data-model.md` or `contracts/`: no data and no interface to the outside changes.

### Source Code

```text
web/src/
├── lib/{fold,fold.test}.ts                          # new
├── projects/{CardTop,Bookmark}.svelte               # new
├── projects/{ProjectCard,LooseCard,VersionRow}.svelte
├── projects/{Drawer,Favorites,FavoriteButton}.svelte
├── projects/Ribbon.svelte                           # removed
├── filament/UsageCard.svelte
└── styles/{projects,favorites,view-3d,cards}.css
PRINTSHOP.md
```

**Structure Decision**: the change stays inside the page's existing folders.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Animating `height` (principle VI) | What's below has to move along with a growing card. It's one element in an open dialog, and ran at 60 frames a second in WebKit. | `translate` alone can move what's below, but the card's own edge and outline would jump or stretch. CSS alone does nothing in Safari. The page already animates this height in Chromium, unlisted. |
