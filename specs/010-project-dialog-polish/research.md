# Research: A Smoother Project Dialog and Better Favorite Marks

Measured on 2026-12-28 on the owner's Mac with the demo, 1280 × 900, project "headphone stand". WebKit is the Mac's own (Safari
27.3 is installed), through a small test window; Chromium is 156. The rig is not in the repository.

## 1. Why a version jumps

| Engine | Opening, height of the version | First quarter-second |
|---|---|---|
| WebKit | 94 → 542 px in **one frame** | nothing to see |
| Chromium | 94 → 542 px in about 0.33 s | half of it within 50 ms, three quarters within 100 ms |

`projects.css` animates `::details-content` to `height: auto` with `interpolate-size`. `CSS.supports` says WebKit has neither that
nor `calc-size()`. Even where it works, the curve starts so fast that it reads as a jump.

The "No animations" rule is written for `*`, `*::before` and `*::after`, which doesn't cover `::details-content`.

**Decision**: animate the height from a script, from and to measured pixels, over 0.34 s with an ease-in-out curve.

Trial in WebKit, with the page's own content:

| Case | Result |
|---|---|
| Open | 21 steps, longest frame 18 ms, clicked row still |
| Close | 21 steps, longest frame 45 ms (the first), clicked row still |
| Click again after 120 ms | turns around from 398 px, no jump |
| Close the last version, scrolled to the end | clicked row slides **562 px** down, because the page gets shorter |
| End of every close | the full height **flashes for one frame** |

So the plan holds room at the end, and sets the closed state before the animation ends.

**Alternatives considered**
- *Keep the CSS, wait for Safari*: leaves the fault where the owner sees it.
- *`translate` for what's below and `clip-path` for the card*: `clip-path` isn't on the allowed list either, the outline and shadow
  would be cut, and turning around midway is harder.
- *A view transition*: a snapshot, so it can't turn around, and the 3D view would freeze.
- *Grid rows from `0fr` to `1fr`*: still a layout animation, and closing depends on how each engine hides `<details>`. Not tried.

**The 3.3 s stall**: only in the app's own browser pane, which draws about two frames a second while it's in the background. The old
build does the same, and no script of the page's accounts for the time. In WebKit, 2.5 s after loading, a version opens in 0.34 s.

**After the change**, in WebKit:

| Case | Time | Longest frame | Clicked row |
|---|---|---|---|
| Open | 0.32 to 0.34 s | 37 ms | 0 px |
| Close | 0.33 s | 18 ms | 0 px |
| Turned around after 120 ms | 0.37 s in all | 22 ms | 0 px |
| Close the last one at the end of the card | 0.33 s | 35 ms | 0 px |

With "Reduce motion" it opens at once. Chromium could only be timed in the throttled pane, so its smoothness isn't measured.

**Found on the way**: a version opened from Favorites was never scrolled to, because the dialog couldn't scroll yet, and WebKit then
scrolls to the heading that has the focus one frame later. It now waits for both.

## 2. A top that stays

`position: sticky` works inside the dialog in WebKit (checked: it stays at the dialog's top edge, scrolled 400 px).

**Decision**: only a slim bar stays, with title, bookmark and Close. The whole top is 141 px, a sixth of the dialog on this
screen and more on a phone or a folded one.

**Alternatives considered**
- *The whole top stays*: too tall.
- *Shrink the top while scrolling*: changes the layout during a scroll, which makes the content lurch.
- *Only Close stays*: the name and bookmark must stay too (FR-002).
- *Blurred glass bar*: the manual rules out `backdrop-filter`.

**Close as a cross**: the word needs 69 px and has no edge to line up. A cross in the corner is where people look. Other dialogs
keep the word, at the bottom beside their other buttons.

## 3. The ribbon

- Today it's a child of the drawer and not of its front, so it doesn't move with the front.
- It is cut out with `clip-path`, which also cuts off any shadow. That's why it looks pasted on.
- Shapes and golds: 17 × 27 and 11 × 17 with a gradient and no outline; 17 × 22 and 11 × 14 flat with an outline.
- Room on a front: 182 px tall. The handle is in the middle, the photo ends left of it and the label starts about 116 px down, so the
  corner has room for a ribbon of up to about 24 × 40 px.

**Decision**: one SVG shape, and cloth outside the glass as the owner chose.

**Alternatives considered**: behind the glass, drawn by the shader, and on the label. The owner was offered both and chose the
front edge.

## 4. Actions

**Decision**: switches for the two choices, since the dialog already has one ("Secret"), and the house rule is to reuse pieces.

**Found**: the drawer button is "on" whenever the model is in the drawer, chosen or picked. Pressing it when it was picked
chooses it, and looks like nothing happened.

**Alternatives considered**
- *A "More" menu*: hides four things to save one line.
- *The bookmark in the version's row as a button*: a button inside something that's itself clicked to open.
