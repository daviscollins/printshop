# Data Model: Projects Made of Pieces

## In `project.json`

No field is new. Under `files`, by file name:

| Field | Meaning | Changed |
|---|---|---|
| `part` | The name of the piece the file was put in by hand. Left out when nobody chose. | Meaning stays. Written for every file of a piece that's changed on the page. |
| `current` | `true`: the one to print. | Same. printshop never sets it by itself. |
| `note`, `result`, `by`, `favorite`, `drawer` | As now | No |

- Names of pieces are at most 80 characters, and capitals don't make them different.
- Nothing is written by updating or by looking.
- A file moved to another project leaves `part` and `current` behind. A file renamed in Finder keeps both.

## How files become pieces

For the model files of one project:

1. **Recorded**: files with a `part` are in the piece with that name.
2. **Clear by name**: the others are put together when two names clearly match, and so is everything that's linked that way.
   Two files clearly match when they're in the same folder, and either
   - their words are the same after taking marks off the end, or
   - all the words of one start the other, and every word after that is a mark or a revision word.
3. **Joining recorded pieces**: a group from step 2 joins a recorded piece if it clearly matches files of exactly one, or if
   it gets the same name.
4. Everything else is a piece of its own.

| Kind of word | Examples | Counts |
|---|---|---|
| Mark | `v2`, `V5.1`, `110mm`, `45deg`, `P2S`, `PETG`, `matte` | At the end of either name |
| Revision word | `final`, `fixed`, `copy`, `redesign`, `slow`, `supports` | Only after another file's whole name |
| Bare number | `2`, `17` | Never |

The ending printshop gives a restored file, such as ` (from Dec 24 3.15 PM)`, is taken off first. The result doesn't depend
on the order files are read in.

## What the page gets

**Project**: `pieces` replaces `parts`. `count` still counts model files, and `files` is still everything that isn't one.

**Piece**

| Field | Meaning |
|---|---|
| `name` | Given by hand, or from the file names |
| `files` | Its model files: the marked one first, then newest first |
| `front` | The path of the file that stands for it: the marked one, or else the newest not rated failed, or else the newest |

**Model file**: as a version is today, except:

| Field | Meaning |
|---|---|
| `label` | What sets it apart in its piece. Never empty when there are several. |
| `current` | Marked by the owner. False for a piece's only file. |
| `changes` | `null`, or `{than, list}`: the label of the file before it by date, and what differs |

**The drawer's model** (`cover`): the one with `drawer`, or else the `front` of the piece that changed last and has a
picture, or else any model with one.

## Marks

| What happens | Marks after |
|---|---|
| A file is marked | It has the piece's only mark |
| The mark is taken off | None |
| A marked file is put in a piece that has a mark | That piece's own mark stays |
| A marked file is put in a piece without one | It keeps its mark |
| A marked file becomes its own piece | None: one file needs no mark |
| Two pieces with marks get the same name | The newer of the two files |
