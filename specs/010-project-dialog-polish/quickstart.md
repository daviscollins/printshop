# Checking It: A Smoother Project Dialog and Better Favorite Marks

## Setup

In the `next` worktree:

```bash
cd web && npm run check && npm test
```

```bash
./dev-site.sh
```

Then open `https://printshop-dev.local`, or `http://localhost:8095` on the Mac. **Check in Safari**, not only in the app's browser
pane: the jump was only in Safari's engine.

Before changing anything, take the "before" pictures: the dialog at the top and scrolled, at 1280 and 375 wide; a drawer and a
Favorites card, enlarged; an open version. Also list every action in the dialog, for the owner and for a guest (SC-004).

## 1. Leaving a project (US1)

1. Open "headphone stand" and scroll to the end. The name, bookmark and Close are still there; Close closes it.
2. Measure: the cross ends on the right edge of the 3D view, within 1 px, at 375, 768 and 1280 wide.
3. Repeat with a model under "Not in a project", with a very long name, and as a guest.
4. Escape, a click outside and the browser's Back still close it.
5. Tab through the fields while scrolled: none ends up under the bar.
6. Open the usage counter. It looks as it did, apart from Close.

## 2. Opening versions (US2)

1. Open and close both versions. They unfold, and nothing jumps or flashes.
2. Click twice quickly. It turns around.
3. Scroll to the end and close the last version. The row stays under the pointer. Scroll up: no empty space is left behind.
4. Settings, "Reduce motion", then "No animations": it opens at once with both.
5. Time it in WebKit and Chromium, right after loading the page and again later: under 0.4 s, clicked row 0 px.
6. Open a project from Favorites at one of its versions: already open, and in view below the bar.

## 3. The ribbon (US3, US5)

1. "ripple lamp" (orange) and "dice tower" (gray) are favorites. Mark a yellow model too.
2. Lamp on and off, pointed at, and sliding open: the ribbon moves and dims with the front.
3. Mark a project, a version and a loose model. Put enlarged pictures of all the marks side by side: one shape, one gold.
4. The ribbon covers neither handle, photo nor label, at every column width.

## 4. Actions (US4)

1. Go through the list from before. Each action is there and does the same.
2. "In the drawer": choose another model, the one printshop picked by itself, and "Follow the current version".
3. On a phone: the buttons line up, and the switches stack.
4. As a guest: only Download, with no gaps.

## 5. Other shapes

A partly folded iPhone Duo as a book and as a laptop, and the phone's keyboard open in a notes box.

## Done

Before and after pictures in the chat, then the owner tries it on the demo and approves (SC-007).
