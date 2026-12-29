# Research: Projects Made of Pieces

Read in the code on `dev` at `d046e4f`, and tried on the owner's projects on 2026-12-29 without writing to them.

## Where choices are kept

- **Decision**: keep `part` and `current` under `files` in `project.json`, as they are.
- **Rationale**: existing choices work without a conversion, the owner and Claude already write these fields, and an older
  printshop still reads them.
- **Alternatives**: a `pieces` list at the top of `project.json` could hold empty pieces and an order, which nobody asked
  for, and would need keeping in step with files renamed in Finder. New field names would only add a conversion.

## When names are clear enough

- **Decision**: the rule in FR-009, within one folder, comparing with every other file and not only the first.
- **Tried**: 13 projects, 34 model files. It gave the pieces in the spec's table, and no two different things shared one.
- **What it leaves apart**: `…_110mm_P2S_small_ears`, since "small ears" could be a piece, and the two flag hexagons.
- **Also tried, made up**: `chair 1` and `chair 2`, `lamp` and `lamp_base`, and `pot` in two folders stay apart. `roller.3mf`,
  `roller.stl` and a restored `roller (from Dec 24 3.15 PM).3mf` stay together. printshop writes that last ending itself, so the
  rule takes it off first. Without that, bringing back an earlier save would make a new piece.
- **Alternatives**: today's rule joins names that share two or three words, which is what made parts of different things.
  Comparing the shapes inside the files says more, but two unlike pieces of one design and two versions of one piece can
  differ equally, and STEP files can't be read.

## New files beside recorded ones

- **Decision**: a file with nothing recorded joins a recorded piece if its name clearly matches a file there. If it
  matches files of two pieces, it stays on its own.
- **Rationale**: after one choice by hand, a later `_v5` should still land in the right place. With two candidates it's in
  doubt, and FR-010 says separate.

## How much one choice records

- **Decision**: every file of the pieces a choice touches.
- **Rationale**: `toothpaste_roller` is what ties `…_P2S_45deg` to `…_P2S_redesign`. Taking only that file out would scatter the
  rest. It also keeps a piece's name still when files come and go. The owner sees the whole piece when choosing, so
  this isn't recording a guess (FR-015).
- **Alternatives**: recording only the clicked file breaks FR-013 in that case.

## What a piece and its files are called

- **Decision**: one file has its whole name. Several are named after the words they share, without marks at the end. If
  two pieces would get the same name that way, they keep the marks, and after that the folder's name is added.
- **Rationale**: whole names repeat a little ("Farm Fresh Eggs Egg Carton V5.1"), but cutting is what made "Bambu Lab AMS".
- A file inside a piece is labeled with what's left of its name, or its whole name if nothing is. Today that's "Original",
  which claims something. When two labels are the same, the kind of file is added.

## The one to print

- **Decision**: only a mark made by hand shows. A separate `front` says which file stands for a piece.
- **Rationale**: today `current` does both, so the page calls a file current that nobody chose.
- Two marks in one piece can come from editing by hand or giving two pieces one name. The newer file wins, and the next
  mark made on the page tidies up.

## Renaming in the code

- **Decision**: `Piece`, `ModelFile`, `pieces` and `files` throughout, as a first step that changes nothing to see.
- **Rationale**: "part" already means a printer part in the same page, and leaving "version" in the code invites it back
  into the words. The page and the server are deployed together, and nothing else reads this data.

## A menu for the piece

- **Decision**: an ordinary menu where the text field is.
- **Rationale**: two clicks, works on a phone and with a keyboard, and matches the menu beside it.
- **Alternatives**: dragging rows onto each other is harder to find and to do on a phone, and needs a second way anyway.
