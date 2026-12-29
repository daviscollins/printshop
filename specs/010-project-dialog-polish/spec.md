# Feature Specification: A Smoother Project Dialog and Better Favorite Marks

**Feature Branch**: `010-project-dialog-polish`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "The project dialog needs some love. I think it's mainly from the POC as well. Particularly the close button is in a weird spot. Overall the dialog is a little clunky. I like the way it looks though overall. Also the favorite indicator is rendered poorly in several spots particuarly the project drawers where it doesn't mesh with the liquid glass effect"

## Clarifications

### Session 2026-12-28

- Q: Besides the Close button, which parts of the project dialog feel clunky? → A: Close scrolls away. The
  buttons under each version look clunky. The height jumps sharply when a version is expanded. The general feel
  isn't slick, and doesn't match the satisfying feeling of opening the drawers.
- Q: How should a favorite be marked on a project drawer? → A: With a ribbon over the front edge: cloth, outside
  the glass, folded over the drawer's top edge, with its own shading and shadow.

## What is wrong today

Seen on the demo on 2026-12-28, at 1280 and 375 pixels wide.

| Where | What happens |
| --- | --- |
| Close, wide screen | A bare word level with the middle of the picture. It lines up with neither the dialog's corner nor the right edge of the 3D view under it. |
| Close, phone | It floats above the project's name with the bookmark, on a line of its own. |
| Close, scrolled | It's gone, with the name and the bookmark. A project with two versions is almost twice as tall as the dialog on a computer and almost three times on a phone. |
| Opening a version | Its contents appear in one frame, and everything below jumps down. |
| Buttons under a version | Four or five equally heavy buttons in a row. Two are actions and two are on/off choices, and "on" looks different for each of those two. |
| Favorite on a drawer | A flat yellow shape on top of the glass, without the light, shading or shadow of the things around it. |
| Favorite elsewhere | Drawn differently from place to place: with an outline or without, in two golds, in several proportions. |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Leave a project from anywhere in it (Priority: P1)

The owner opens a project, reads down through its versions, and closes it from where they are. Close is where
they expect it, and stays there.

**Why this priority**: it is the first thing the owner named, and it's used every time a project is opened.

**Independent Test**: open a project with several versions, scroll to the end and close it without scrolling
back, on a computer and on a phone.

**Acceptance Scenarios**:

1. **Given** a project is open, **When** the owner looks for Close, **Then** it's in the dialog's top right
   corner, lined up with the content's right edge.
2. **Given** a long project, **When** the owner scrolls to any point, **Then** the project's name, its bookmark
   and Close can still be seen and used.
3. **Given** a phone, **When** a project is open, **Then** the name, bookmark and Close share one line, and a long
   name is shortened before it reaches them.
4. **Given** a model that isn't in a project is open, **When** the owner looks for Close, **Then** it's in the same
   place and behaves the same.
5. **Given** the owner is scrolled down, **When** they look at the content, **Then** what stays at the top covers
   no more than it needs to, and nothing shows through it in a way that's hard to read.

---

### User Story 2 - Versions open smoothly (Priority: P1)

The owner opens a version and it unfolds, with what's below moving along. Closing folds it back. It feels like
it belongs with the drawers.

**Why this priority**: the sharp jump is the clearest cause of the "clunky" feeling, next to Close.

**Independent Test**: open and close versions at the top, middle and end of a list, quickly and slowly, and
watch for jumps. Repeat with "Reduce motion" and "No animations".

**Acceptance Scenarios**:

1. **Given** a closed version, **When** the owner opens it, **Then** it unfolds in one continuous movement, and the
   versions and sections below move with it.
2. **Given** an open version, **When** the owner closes it, **Then** it folds back the same way.
3. **Given** a version is still unfolding, **When** the owner clicks it again, **Then** it turns around from where
   it is, without a jump.
4. **Given** the owner clicks a version, **When** it opens, **Then** the row they clicked stays under the pointer.
5. **Given** opening a version also shows it in 3D, **When** both happen, **Then** the unfolding doesn't stutter.
6. **Given** "Reduce motion" or "No animations" is chosen, **When** a version is opened, **Then** it opens at once.

---

### User Story 3 - A ribbon that belongs on the drawer (Priority: P1)

A favorite project's drawer has a gold cloth ribbon folded over the top edge of its front. It's lit like the
rest of the cart and lies on the glass.

**Why this priority**: the drawers are the part of the page the owner likes most, and the mark spoils them.

**Independent Test**: look at drawers with and without a photo, with dark, light and yellow models behind the
glass, with the lamp on and off, and compare them with pictures from before.

**Acceptance Scenarios**:

1. **Given** a favorite project, **When** its drawer is shown, **Then** the ribbon visibly comes over the front's
   top edge, with a fold, shading that agrees with the light on the cart, and a shadow on the glass.
2. **Given** a yellow or orange model behind the glass, **When** the drawer is shown, **Then** the ribbon still
   stands out from it.
3. **Given** the drawer slides open or is pointed at, **When** it moves, **Then** the ribbon moves as part of it.
4. **Given** the lamp is off, **When** the drawers dim, **Then** the ribbon dims with them.
5. **Given** any drawer, **When** it has a ribbon, **Then** the ribbon covers neither the handle, the photo nor the
   label.

---

### User Story 4 - Calmer actions under a version (Priority: P2)

Under an open version, what the owner does most stands out, and the rest is there without competing. What is
an action and what is an on/off choice can be told apart.

**Why this priority**: the owner named these buttons. The dialog works without this, so it comes after the above.

**Independent Test**: for a version that offers every action, and one that offers the fewest, carry out each
action and check that it does what it did before.

**Acceptance Scenarios**:

1. **Given** an open version, **When** the owner looks at its actions, **Then** one main action stands out and the
   others are quieter.
2. **Given** a project with several models, **When** the owner wants another one in its drawer, **Then** they choose it
   once for the project, beside its pictures, and see which one is there now.
3. **Given** a phone, **When** a version is open, **Then** the actions are lined up, with no button left alone at an
   odd width.
4. **Given** any action offered today, **When** the owner looks for it, **Then** it's in the dialog, in plain sight or
   at most one click away.

---

### User Story 5 - One bookmark everywhere (Priority: P2)

Wherever printshop says something is a favorite, it's recognizably the same ribbon.

**Why this priority**: it finishes the job started on the drawers. Each place works on its own until then.

**Independent Test**: mark a project, a version and a loose model as favorites, and compare every place that
shows it side by side, enlarged.

**Acceptance Scenarios**:

1. **Given** favorites of each kind, **When** the marks are compared, **Then** they share one shape and one gold.
2. **Given** the cards in the Favorites section, **When** they're shown, **Then** the ribbon folds over the card's
   edge as it does on a drawer.
3. **Given** a bookmark that can be pressed, **When** it's off, **Then** it's an empty outline of that same shape,
   and pressing it fills it without anything beside it moving.
4. **Given** a version's row, **When** it is a favorite, **Then** its bookmark is centered on the same line as the
   rating and the arrow.

### Edge Cases

- A project with no picture, no versions, or only one version.
- A very long project name, while scrolled and on a phone.
- A project opened straight at one of its versions: that version is already open and in view, without unfolding.
- A version with long notes, many prints and many earlier saves, taller than the dialog.
- Typing in a notes box while the phone's keyboard takes half the screen: the top must not crowd it out.
- A question that covers the dialog, such as leaving unsaved changes, and error messages: both are still seen
  when scrolled.
- Guests: no bookmark to press and fewer actions, with Close in the same place and no gap where the bookmark was.
- A partly folded iPhone Duo, like a book and like a laptop.
- A project printing now, whose drawer has the ribbon and the "Printing now" line.

## Requirements *(mandatory)*

### Functional Requirements

**The dialog**

- **FR-001**: Close MUST be in the top right corner of the project dialog, with its right edge on the content's
  right edge.
- **FR-002**: The project's name, bookmark and Close MUST stay visible and usable at every scroll position.
- **FR-003**: Dialogs for models outside a project MUST have the same top as projects.
- **FR-004**: Close, Escape and clicking outside MUST keep working as they do now, including the question about
  unsaved changes and the browser's Back button.
- **FR-005**: The dialog MUST keep its look: paper, colors, type, two columns and the dark 3D view. This is a
  refinement, not a redesign.
- **FR-006**: Everything that can be seen or done in the dialog today MUST still be possible.

**Versions**

- **FR-007**: A version MUST open and close in one continuous movement that can be reversed midway, with what's
  below moving along.
- **FR-008**: Opening or closing a version MUST NOT move the row that was clicked.
- **FR-009**: Movement in the dialog MUST follow printshop's own motion settings.
- **FR-010**: The actions under a version MUST show one main action, with the others quieter.
- **FR-011**: On/off choices under a version MUST look different from actions, and alike when on.

**Favorite marks**

- **FR-012**: On drawers and on the cards in Favorites, the mark MUST be a cloth ribbon folded over the top edge,
  with shading and a shadow that agree with the light around it.
- **FR-013**: The ribbon MUST NOT cover a drawer's handle, photo or label, and MUST move and dim with the drawer.
- **FR-014**: All favorite marks MUST share one shape and one gold.
- **FR-015**: The mark MUST be recognizable without color, by its shape, and MUST keep its name for screen readers.
- **FR-016**: The mark MUST NOT use glows, badges or accent-colored labels.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A project can be closed with one click from any scroll position, on a computer and on a phone.
- **SC-002**: Close, the bookmark and the content's edges line up to within 1 pixel, measured at phone, tablet and
  computer widths.
- **SC-003**: A version opens in under 0.4 seconds, with no single frame in which the content below jumps, and the
  clicked row moves by 0 pixels.
- **SC-004**: Every action available in the dialog before is available after, checked against a list made
  beforehand, for the owner and for guests.
- **SC-005**: Side by side and enlarged, all favorite marks show the same shape and gold.
- **SC-006**: A favorite drawer can be picked out from arm's length with any of the demo's models behind the glass.
- **SC-007**: The owner approves before and after pictures of the dialog, the drawers and the Favorites cards, and
  says on the demo that the dialog no longer feels clunky.

## Assumptions

- "The height jumps" refers to a version's contents appearing at once when it's opened.
- The answer about clunkiness didn't pick the order of the sections or the uneven columns, so both stay as they
  are.
- Other dialogs (spools, accessories, settings and so on) are out of scope. Most have Close at the bottom beside
  their other buttons, which suits them. If one shares a piece that changes here, it must not look worse.
- What can be marked as a favorite, and how it's saved, doesn't change. Nor does what guests may see.
- The feel of opening the drawers is the standard to match. The drawers' own movement and glass don't change.
- printshop's rules limit what may be animated, and unfolding a version may need an exception to them. The plan
  settles that.
- The exact look of the ribbon and of the actions is settled with pictures on the demo, before anything lands.
