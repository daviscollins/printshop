# Feature Specification: Filament Usage and Finished Rolls

**Feature Branch**: `006-filament-usage`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "Lets add a section for filament usage stats. I'm about to finish my first roll so now is the time to flesh out what happens in that scenario as well", and then: "something similar to that filament chicken idea ... some sort of special indicator that i'm pushing this roll to the edge. not necessarily a error or treating it like something bad, more just a fun warning. This is hobby printing afterall not some print farm"

## Clarifications

### Session 2026-12-27

- Q: When a roll reads empty, what should happen? → A: printshop asks, once nothing is printing from it; the owner finishes it or says there's some left.
- Q: Where should the filament usage stats live? → A: Inside the Filament tab, not a new tab.
- Q: How does the owner get to it? → A: printshop has no second level of navigation, on any tab. Secondary things are objects you open: a counter hangs beside the search, showing the grams used, and pressing it opens a big card laid out like a project's. (A "Usage" filter button, words under the tabs and extra tab trays were tried and dropped.) Information sits on a card of some sort, never straight on the wall.
- Q: What should guests see of the usage stats? → A: Totals without costs, with a setting that hides the stats from guests, since some people might be embarrassed by how much filament they use.
- Q: Should a filament chicken win be remembered? → A: Yes. A tally of close calls won in the usage stats and on the roll. (A cheer, tried as a rubber stamp on the job's label, was dropped as corny, and with it a stamp for a print that needs more than the roll holds.) The project whose print won has "Contains magic filament" in small, faded print on its drawer, and that is all.
- Q: At what point is a roll "on the edge"? → A: At a weight the owner sets in Settings, 30 g to start.
- Q: How strong should the sign be? → A: Subtle while a roll is in the danger zone. When it reads 0 g and is still printing, something funny hinting that the roll is magical.
- Q: What is the subtle sign? → A: A nervous wobble, not a sweat drop.
- Q: When may the "is it finished?" question appear? → A: Only once the print that used the roll is over. While printing, a roll is in one of three states: standard, wobble or superpower.
- Q: What does superpower look like? → A: Godlike, not fire: a golden halo and slowly turning rays of light, pouring out behind the neighboring spools in the AMS; on the shelf the spool also floats. Clearly different from the wishlist sparkles.
- Q: Where does a low roll wobble? → A: On the shelf only, gently. A spool in the AMS never wobbles.
- Q: What about a low roll that isn't printing? → A: It is scared: the closer the mouse gets, the more it trembles and leans away, and it settles once the mouse leaves.
- Q: How is the spool in use shown? → A: Its filament leaves the AMS in a PTFE tube, the color muted by the tube's wall, and goes off the desk to the printer, which isn't drawn, by the shortest way in one sweeping bend: PTFE tubes work worse the longer they are. No feed hole, and never into the part.
- Added by the owner while building: the demo gets a few quick triggers for scenarios, so testing doesn't mean going through the wizards again and again. A later spec expands this.
- Added by the owner while building: the AMS units at the top of the page must show which slot, and so which color, is being printed from, on every print. It is important.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Filament chicken (Priority: P1)

A roll is nearly gone and the owner keeps printing from it anyway. printshop joins in: the roll gets a quiet sign that it is being pushed to the edge, and if it keeps printing past 0 g, a funny one that treats it as magic. It is part of the fun of the desk, never an error or a telling-off.

**Why this priority**: The owner is doing this right now, and it happens again with every roll.

**Independent Test**: With a made-up printer, print from a roll below the set weight, then from a full one, and compare what the desk and the Filament tab show.

**Acceptance Scenarios**:

1. **Given** a roll at or under the owner's on-the-edge weight (30 g unless changed), **When** the owner looks at it, **Then** it shows a subtle "on the edge" sign, a small nervous shiver of its spool on the shelf now and then, never in the AMS. If it isn't part of the running print, it also trembles harder and leans away as the mouse comes near. No sweat drop: filament is meant to be dry.
2. **Given** such a roll is feeding a running print, **When** the owner looks at the printer and its job, **Then** they can see the gamble is on.
3. **Given** the estimate already reads 0 g and the print is still running, **When** the owner looks, **Then** the subtle sign gives way to the superpower state, a golden halo and rays of light around the nearly bare spool, and the roll is not yet offered as finished.
4. **Given** the print ends and the roll still has filament, **When** the owner looks, **Then** the win is added to the tally in the usage stats and on the roll. Nothing pops up: the wobble and the glow are whimsy enough.
5. **Given** the roll runs out first and another takes over or the printer pauses, **When** the owner looks, **Then** the tone stays light and the roll moves on to being finished (User Story 2).
6. **Given** motion is reduced or off, **When** either sign shows, **Then** it is still readable without moving: the shiver is replaced by small still shake lines beside the spool.

---

### User Story 2 - Finish a roll (Priority: P1)

A roll runs out. The owner sees printshop recognize it, the roll is recorded as finished with the date, it leaves the shelves of filament on hand, and the owner learns whether another of that filament is here or on the way.

**Why this priority**: It is about to happen. Today a roll can read 0 g and stay "Open" on the shelf until the owner changes its status by hand.

**Independent Test**: With a made-up printer, run a roll down to empty, take it out of its slot, and check what the Filament tab shows before and after.

**Acceptance Scenarios**:

1. **Given** an open roll, **When** it becomes finished, **Then** it leaves the shelves of filament on hand, is found under "Finished", and shows the date it finished.
2. **Given** the last roll of a filament and none on the way, **When** it is finished, **Then** the owner is told there is none left, with the roll's "Buy again" link if it has one.
3. **Given** another roll of the same filament here or on the way, **When** one is finished, **Then** the owner is told how many are left or coming.
4. **Given** a roll that reads 0 g but still has filament on it, **When** the owner says it is not finished and enters or weighs what is left, **Then** it stays open with that weight and is not asked about again until it next reads empty.
5. **Given** a roll marked finished by mistake, **When** the owner reopens it, **Then** it returns to the shelf with its history and the finish date is cleared.
6. **Given** a finished roll, **When** Bambu or the printer reports on it again, **Then** it does not return to the shelf by itself unless the printer reads filament on it in a slot.

**How a roll becomes finished**: when a roll reads empty and the print that used it is over, printshop asks, and the owner confirms with one action or says there is some left. It never marks a roll finished by itself. During a print it never asks, also not while a roll waits for its color's next turn or after it ran out and another took over.

---

### User Story 3 - See how much filament gets used (Priority: P2)

The owner opens the usage section on the Filament tab and sees how much filament has been used over time and what it went on: by material, by color and by project.

**Why this priority**: It is the section the request names, and it stays useful every day. It comes second only because the first roll won't wait.

**Independent Test**: With a made-up set of prints and rolls, open the section and compare each figure with a hand count.

**Acceptance Scenarios**:

1. **Given** recorded prints, **When** the owner opens the section, **Then** they see grams used in total and month by month.
2. **Given** prints using several filaments, **When** they look at the breakdown, **Then** grams are split by material and by color, most used first.
3. **Given** prints matched to projects, **When** they look at the breakdown, **Then** they see which projects used the most, with unmatched prints counted as such.
4. **Given** some use that can't be tied to a filament, **When** a breakdown is shown, **Then** that amount appears as "Unknown" rather than being left out or guessed.
5. **Given** costs are turned on in Settings and prices are known, **When** the owner views usage, **Then** they see what the used filament cost, and how much of it has no price.
6. **Given** a new installation with no prints, **When** the section is opened, **Then** it says what will appear there and why it is empty.

**Where the section lives**: in a card that opens from the counter on the Filament tab, with its own address (`/usage`).

---

### User Story 4 - Look back at a roll (Priority: P3)

The owner opens a finished roll and sees how long it lasted and what it was printed into.

**Why this priority**: It makes finishing a roll worth something, but nothing depends on it.

**Independent Test**: Finish a roll with recorded prints and open it from "Finished".

**Acceptance Scenarios**:

1. **Given** a finished roll, **When** the owner opens it, **Then** they see when it was opened and finished, and the prints recorded on it with the grams each used.
2. **Given** a roll with use printshop never saw, **When** it is opened, **Then** the difference between its full weight and the recorded prints is shown as not recorded.

**Which slot is printing** (part of this user story's groundwork, shipped with it): while a print runs, the AMS at the top of the page marks the slot it is printing from, so the color in use is visible at a glance. The mark is the filament itself: it comes off the roll, and leaves from under the AMS in a milky PTFE tube that mutes its color, in one sweep off the nearer side of the desk. No glow, badge, label or feed hole, and it stays clear of the part. The tube moves at each color change, goes when nothing is being fed, and is readable with motion off.

---

### User Story 5 - Jump to a scenario in the demo (Priority: P1)

Someone trying a change in the demo picks a scenario and is looking at it at once, without going through the welcome or setup wizards.

**Why this priority**: The other stories are tried on the demo, and their moments (a nearly empty roll, a roll at 0 g mid-print) can't be waited for.

**Independent Test**: Pick each scenario from a freshly loaded demo and see its state.

**Acceptance Scenarios**:

1. **Given** the demo, **When** a scenario is picked, **Then** the page shows it at once: a low roll printing (the wobble), a roll at 0 g still printing (the magic), a roll that reads empty (the question), or a print finishing on a low roll (the win).
2. **Given** a scenario is showing, **When** another is picked or the page is reloaded without one, **Then** nothing of the last one is left over.
3. **Given** a real printshop, **When** anyone uses it, **Then** there are no scenario triggers.

### Edge Cases

- A roll runs out mid-print and the AMS carries on with another: each roll is credited with its own share, and only the empty one is offered as finished.
- The printer's estimate says 0 g while filament remains, or says some remains on a bare spool: the owner can overrule either, and a hand entry wins over syncing.
- A roll is taken out nearly, but not quite, empty and thrown away: the owner can mark it finished at any weight, and the remainder is not counted as printed.
- A roll without a Bambu tag: it can be finished by hand, and its use is only what the owner subtracts.
- A refill goes onto an empty reusable spool: it is a new roll, and the finished one keeps its own history.
- A finished roll is deleted: usage totals don't shrink.
- Failed or stopped prints: the filament they consumed counts as used.
- Prints too small for the printer's estimate to register: they are not dropped from the totals.
- Rolls already at 0 g when this arrives: they are handled like any newly empty roll, with no invented finish date.
- A guest looks: they see no costs and nothing naming a secret project. With the stats hidden from guests, they see none of the usage figures or a roll's print history.
- A secret project's filament still counts in a guest's totals, but is not listed as a project.

## Requirements *(mandatory)*

### Functional Requirements

**Demo scenarios**

- **FR-024**: The demo MUST offer quick triggers for: a low roll printing, a 0 g roll still printing, a roll that reads empty, and a print finishing on a low roll. None needs a wizard or a welcome box, and each can be opened by a link.
- **FR-025**: The triggers MUST NOT exist outside the demo.

**Finishing a roll**

- **FR-023**: While a print runs, the AMS units at the top of the page MUST mark the slot being printed from, on any roll, updating as the printer changes slots. If the printer doesn't say, nothing is marked.
- **FR-001**: printshop MUST recognize a roll that has run out and handle it as User Story 2 sets out.
- **FR-002**: The owner MUST be able to mark any roll on hand as finished, and to reopen a finished one.
- **FR-003**: A finished roll MUST keep its record: the date it finished, its details, price and history.
- **FR-004**: A finished roll MUST NOT count as filament on hand, as running low or as available for a project.
- **FR-005**: On finishing, printshop MUST say how many more of that filament are here or on the way, and offer the roll's "Buy again" link if there is one.
- **FR-006**: Recognizing an empty roll MUST NOT overwrite a weight the owner entered by hand.
- **FR-007**: Finishing or reopening a roll MUST change nothing in the printer or the Bambu account.

**Filament chicken**

- **FR-008**: A roll on hand at or under the on-the-edge weight, which the owner sets in Settings and which starts at 30 g, MUST carry a subtle "on the edge" sign, visibly different from the existing "low" label, which counts all rolls of a filament together.
- **FR-009**: While such a roll feeds a running print, the sign MUST also show with the print.
- **FR-022**: While a roll reads 0 g and is still feeding a running print, the subtle sign MUST give way to a funny one hinting that the roll is magical: a golden halo with slowly turning rays of light, in the AMS and on the shelf, with no flames, stars or sparkles. It shows only then, and holds still when motion is reduced.
- **FR-010**: The signs MUST NOT look or read like an error, block anything or need dismissing, and MUST follow the motion settings.
- **FR-021**: A print that finishes while fed by an on-the-edge roll that never ran out counts as one win. printshop MUST keep the tally per roll and in total, count each print once, and keep it when the roll is finished or deleted. A failed or stopped print is neither a win nor shown as a loss.

**Usage**

- **FR-011**: printshop MUST show grams used in total and by month.
- **FR-012**: printshop MUST show grams used by material, by color and by project.
- **FR-013**: Use that can't be attributed MUST be shown as unknown. Figures MUST say which date they start from.
- **FR-014**: Totals MUST count each print once, even when it is known both from the Bambu account and from the printer.
- **FR-015**: Totals MUST NOT shrink when a roll is finished or deleted, or when old entries age out of the print log.
- **FR-016**: When costs are on in Settings, the owner MUST see the cost of the filament used; unpriced use MUST be stated, not counted as free.
- **FR-017**: The owner MUST be able to see, for any roll, the prints recorded on it.
- **FR-018**: Guests MUST NOT see costs, secret projects or their print names in any figure or list. Otherwise guests see the usage figures, unless the owner hides them.
- **FR-020**: The owner MUST be able to hide the usage stats, including each roll's print history, from guests with a setting. Guests see them by default. While hidden, the figures MUST NOT be sent to a guest at all.
- **FR-019**: The section MUST work on the demo with made-up data, and fit every screen size printshop supports.

### Key Entities

- **Roll (spool)**: one roll of filament: what it is, full and remaining weight, price, state, when it was opened and now when it was finished.
- **Print**: one job: when, what it was called, whether it finished, total grams, and the project it belongs to if known.
- **Close call**: a chicken win: which roll, which print, when.
- **Use**: grams one print, or one hand entry, took from one roll. It outlives the roll and the print log entry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Finishing a roll takes the owner at most one action.
- **SC-002**: No roll that has been dealt with stays on the shelf of filament on hand at 0 g.
- **SC-003**: The owner can find this month's use and their most used filament within 10 seconds of opening the section.
- **SC-004**: The total shown matches the sum of the recorded prints and hand entries to within 1%.
- **SC-005**: No amount of use is shown under a filament or project it didn't come from.

## Assumptions

- Usage starts from what printshop already has: the Bambu account's print history (total grams per print), its own print log (grams per tagged roll, rounded by the printer's estimate) and hand entries. Older per-filament detail may not be recoverable, so early breakdowns will have an "Unknown" share. Whether Bambu's history carries a per-filament split is to be checked in planning.
- Reading more from data Bambu already sends is fine; nothing new is sent to the printer.
- Printing hours and upkeep stay on the Equipment tab; this section is about filament.
- Predicting when a filament will run out, automatic reordering, exporting figures are out of scope.
- "Filament chicken" grows out of the idea of that name in IDEAS.md. What a running print still needs may not be knowable for every print; the sign then rests on the weight left alone. Planning checks this.
- More demo scenarios, and anything beyond these four, belong to a later spec.
- Guests see the sign too: it shows nothing they can't already see.
- The look is designed during planning and shown to the owner before and after, as for any visible change.
