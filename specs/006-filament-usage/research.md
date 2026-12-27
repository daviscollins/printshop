# Research: Filament Usage and Finished Rolls

## 1. Does Bambu's print history split a print by filament?

- **Unverified.** printshop keeps only a task's total (`parse_task`). The community field name is `amsDetailMapping`
  (per filament: `weight`, `filamentType`, `sourceColor`, `filamentId`, `amsId`, `slotId`), but a web search on
  2026-12-27 found no documentation of it, and checking it for real needs the saved Bambu login.
- **Decision**: read it defensively. A task whose split is missing or doesn't add up is one "Unknown" line with its total.
  The first implementation task logs the field names only (never values) from one sync on a real installation.
- **Backfill**: `fetch_history` pages on until a page holds nothing new, comparing parsed prints. A new parsed field
  makes old prints differ, so the history is read again once by itself. This is as many requests as a first sync.
- **Alternative**: slice data from project 3MFs. It only covers sliced files kept in a project.

## 2. Which spool is feeding a print?

- **Decision**: the report's `ams.tray_now` (`unit*4 + tray`; 254 external, 255 none). `merge_report` already keeps it
  between partial reports. With two nozzles, read `device.extruder.info[].snow` (`unit << 8 | tray`), and if it makes no
  sense, say nothing is feeding. Both are from memory of community documentation and need a real-report check;
  `snow` is untried (there is no X2D).
- **Rationale**: without it, a print with a small or multicolor use can't be credited to a roll (many logged
  prints record no grams), and "feeding a running print" can't be told from "loaded".

## 3. How is a run-out told from a filament change?

- **Decision**: a spool ran out if it was feeding during a print and its slot then read empty while the print was still
  running or paused. A multicolor change leaves the slot occupied.
- **Unverified**: that a real AMS reads the slot empty after a run-out. A spool that reads 0 g is offered as finished
  anyway, so a miss costs a chicken tally that shouldn't have counted, not a stuck roll.

## 4. What does a running print still need?

- **Decision**: if the account's task list holds the running task with a weight, need = weight x (1 - progress) per
  filament. Ask for a sync when a print starts. Otherwise unknown, and the sign rests on the weight left.
- **Unverified**: that a running task is listed. Spec FR-009 already allows for unknown.

## 5. Where do usage figures come from, and how do they last?

- **Decision**: work them out when asked, from `history.json` (never trimmed), `prints.json` (stop trimming at 500)
  and a new `used` list in `library.json` for hand entries. No new data file.
- **Rationale**: one source of each fact (Constitution I, IV). 10,000 prints are about 2 MB.
- **Alternative**: a stored usage ledger. It would duplicate the logs and need keeping in step.
- **Counting once**: the rule `maintenance.all_prints` already uses (same job id, or starts within 20 minutes).

## 6. Failed and stopped prints

- **Decision**: the measured drop from the print log if there is one; otherwise the task's planned weight x
  (time run / planned time, at most 1). The task's weight is the sliced estimate for the whole print.
- **Note**: the Equipment tab's kilogram total counts the full weight today. It should use the same figure.

## 7. Charts

- **Decision**: horizontal bars and month columns drawn with HTML and CSS. No package (Constitution IV).

## 8. Moving the spools

- **Decision**: the wobble and the mouse-shy trembling are one motion, moved frame by frame from script with `translate`,
  `rotate` and `scale`. The wobble is short bursts of it. Nothing in the AMS moves.
- **Rationale**: as a CSS animation the wobble was choppy in the owner's Safari, while the scripted one on the same spool
  was smooth. Counting `requestAnimationFrame` calls didn't show it (60 a second either way), so judge it by eye, in Safari.
  The cause isn't known; the shelf's spools also carry a scroll-driven animation (`roll-shine`).

## 9. The preview of the running print

- It can take a few seconds to appear. For now a faint light on the mat shows where it will stand. Making it load faster
  is for a spec of its own; what takes the time hasn't been measured.
