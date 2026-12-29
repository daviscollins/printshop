# Checking It: Projects Made of Pieces

## Setup

Before changing anything, take the "before" pictures on the demo at 1280 and 375 wide: "chess set", "headphone stand" and a
row of drawers. List every action in an open row, for the owner and for a guest (SC-003).

In the `next` worktree:

```bash
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

```bash
cd web && npm run check && npm test
```

```bash
./dev-site.sh
```

Then open `https://printshop-dev.local`, or `http://localhost:8095` on the Mac.

## 1. What a project is made of (US1)

1. "chess set": one row for each piece, each name once, and "version" nowhere. Its drawer says how many pieces.
2. "headphone stand": one heading with "2 files", and both rows under it. Its drawer says "2 files".
3. Measure: rows, headings and the 3D view share their left and right edges, within 1 px, at 375, 768 and 1280.
4. The tests hold every project of the spec's table, with made-up names of the same form, and give the same pieces for the
   files in any order.

## 2. Together and apart (US2)

1. In "chess set", open a row and choose another piece: two clicks, no typing, and they're one.
2. Open it again and choose "New piece". It's as it was.
3. Rename both kinds of piece. No file is renamed.
4. Tests: a choice holds when files are added and removed, when the file that tied others together is taken out, and when a
   file is renamed in Finder. A `project.json` with a typo refuses the change, and the file stays as it is.

## 3. The one to print (US3)

1. In "headphone stand", mark the older file. It comes first and says so, and the drawer and the 3D view follow.
2. Take the mark off. No file says it's the one, and the newest comes first.
3. Tests: each line of the table under [Marks](./data-model.md#marks).

## 4. Comparing (US4)

1. Open a file with differences: the heading names the other file.
2. Compare in 3D: it offers the other files of that piece, and nothing for a piece with one file.

## 5. Around it

1. Favorites, search, assigning a print and "Bring back as a new file" work, and the restored file is in the same piece.
2. As a guest: the same pieces and marks, nothing to change them with, and no gaps. The tests check that a secret project's
   files still can't be opened.
3. A phone, a partly folded iPhone Duo, and the keyboard alone.

## 6. On the real folder, only looking

The preview has a copy of the library and reads the real projects, but can't change them:

```bash
./preview.sh
```

Compare `http://localhost:8097` with the spec's table. No file in the projects folder has changed (SC-006).

## Done

Before and after pictures in the chat, then the owner tries it on the demo and approves (SC-007).
