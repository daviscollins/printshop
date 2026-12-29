# Contract: Switching Desks

The look is the "Tray" in [the mockup](../mockups/desks.js).

- Only there with two or more printers. With one, the page is laid out as before, to the pixel.
- Under the header, its left edge on the wordmark's and the AMS's. The same place on the standard and minimal desk,
  in that desk's own material.
- All segments are one width. Name, then state. On a phone the state is under the name. More than four on a phone
  scroll inside the tray, with the one in front in view.
- `role="tablist"`, labeled "Printer". Left and right arrows move, as on the tabs. Each segment's label says the state
  in full, such as "A1 mini, printing, 71%".
- Switching changes, in one step: the desk, the wordmark's colors, the Equipment tab's desk, hours, maintenance and
  board, "Add accessory", and a hidden Equipment tab too. It doesn't change the tab, the search or the scroll position.
- A card that's open keeps the printer it was opened for.
- `prefs.reduced`: no slide. Only `translate` is animated.
- Pressing another segment during a slide goes to that one. The slides don't queue up.

## Each desk's decor

- The Equipment tab's desk has its own decor for each printer, by its place in the tray (`equipment/decor.ts`): the
  plant, a picture of Ari, a mug, a picture of Wyatt, a cactus, a rubber duck, then a picture and an ornament together.
- It goes where the plant was, a picture level with the hour meter. It gives way when the wall is short of room.

## Words that name the printer when there are several

| Where | One printer | Several |
| --- | --- | --- |
| Spool | AMS 2 Pro slot 1 | P2S, AMS 2 Pro slot 1 |
| Accessory in use at this desk | On the printer | On the printer |
| Accessory in use at another | | On the A1 mini |
| Fits none that are set up | For P1S | For P1S |

## The wizard

- With 5 printers or more, adding one first says the page is designed for up to 5. "Add anyway" goes on.
- Settings, "Printers": a row for each, with its name and Change, and "Add printer". Bambu's account has its own row.
- "Add printer" starts at the model, then the connection. The Bambu step only comes if nobody is signed in.
- Change has the name, the connection, another model, and "Remove printer".
- Removing asks first: "Its desk goes. Your spools, prints, accessories and its upkeep are kept."
- In "Add accessory", "One printer for now" goes. Picking a printer there opens the wizard.

## The mat

The mat doesn't change between printers. The desk is as tall as its tallest printer needs at this width, and each
device remembers how tall that was. It grows the first time a taller one is in front. With one printer nothing is
reserved.

## Settings

"Connections" has the printers, with "Add printer", under "Printers", and the Bambu account under "Account".
