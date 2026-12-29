# Feature Specification: Several Printers, a Desk for Each

**Feature Branch**: `009-multiple-printers`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "Lets do the multi printer support now. I think it actually might be pretty straightforward if we have some sort of way to shift from desk to desk and each desk being a different printer setup. Accessories that are compatible with a particular model should show say on both printers of 2 even if they're different models. The compatibility determines if it shows up on the board."

**Added while drafting**: "I suppose the setup wizard should allow for configuring more printers. Unless there's a reason for a limit I guess we shouldn't set one"

## Clarifications

### Session 2026-12-28

- Q: At one printer's desk, what is seen of the others? → A: Where desks are switched, each printer's
  name and how its print is going.
- Q: Which desk is in front when printshop opens? → A: The last one used on that device.
- Q: Where do accessories go that fit none of the printers? → A: On every board, labeled with the printer
  they're for.
- Q: Is there a limit on the number of printers? → A: A soft one, of 5. Adding more works, after a warning that the
  page may not look its best. (First answered "No", and changed on 2026-12-28.)
- Q: How are desks switched? → A: With a sliding tray like the tabs', in the desk's dark plastic, at the top of
  the desk under the name. The desk slides sideways. Chosen from three on the demo (`mockups/`).
- Q: Does the desk on the Equipment tab change too? → A: Yes, together with the one at the top: that printer's
  drawing and AMS units, its hours, its maintenance list and its board.

## What belongs to a desk, and what is shared

| Each printer has its own | All printers share |
| --- | --- |
| Desk: running print, slots, readings, warnings | Spools, their weights and where they're kept |
| Connection and state of the connection | Projects, print history and filament used |
| Printer and AMS units on the Equipment tab | Accessories: one item, one count, on every board it fits |
| What is on the printer: plate, hotend or tools | Orders and the wishlist |
| Upkeep: what's due and when it was last done | Bambu account, settings, guests |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Add another printer and move between desks (Priority: P1)

An owner with one printer set up adds a second in the setup wizard. Each printer has a desk of its own, and
the owner shifts from one to the other. printshop follows both all the time, whichever is in front.

**Why this priority**: it is the feature. Someone who installed printshop has an H3C and a P3C and can only
follow one.

**Independent Test**: with made-up reports from two printers of different models, add the second, switch
between the desks, and check that each shows its own print, slots and readings.

**Acceptance Scenarios**:

1. **Given** one printer set up, **When** the owner adds another in the wizard, **Then** it gets its own
   desk, that desk comes to the front, and nothing about the first printer changes.
2. **Given** two printers, **When** the owner switches desks, **Then** the desk, the Equipment tab and its
   upkeep are the other printer's, and the open tab stays open. With the Equipment tab open, its desk, hours,
   maintenance list and board change at the same moment as the desk at the top.
3. **Given** both are printing, **When** the owner is at one desk, **Then** the other's name and progress can
   be read where desks are switched.
4. **Given** a print finishes or fails on a printer whose desk isn't in front, **When** the owner looks at the
   page, **Then** they can tell without switching.
5. **Given** the owner last used the P3C's desk on their phone, **When** they open printshop there again,
   **Then** the P3C's desk is in front. Another device keeps its own.
6. **Given** one printer set up, **When** the page opens, **Then** it looks as it did before this feature,
   with nothing for switching desks.

---

### User Story 2 - One filament library for all printers (Priority: P1)

Every printer uses the same spools. A spool shows which printer it is loaded in, and what any printer uses
comes off it.

**Why this priority**: following two printers is worth little if the weights go wrong, and wrong weights are
hard to put right later.

**Independent Test**: with two printers printing at once, each from its own slot 1, check that each spool
loses only what its own print used. Then move a spool from one printer to the other.

**Acceptance Scenarios**:

1. **Given** two printers printing at the same time, **When** both finish, **Then** each spool has lost only
   what its own printer used.
2. **Given** a spool loaded in the P3C, **When** the owner is at the P2S's desk and opens the Filament tab,
   **Then** the spool is there and says it's in the P3C, with its slot.
3. **Given** a spool is moved from one printer to another, **When** the second printer reports it, **Then** it
   is shown only in the second, with its weight kept.
4. **Given** a spool without a Bambu tag picked by hand for slot 1 of one printer, **When** the owner looks at
   slot 1 of the other, **Then** that slot is unaffected.

---

### User Story 3 - Accessories on every board they fit (Priority: P2)

The pegboard shows the accessories that fit the printer whose desk is in front. One that fits several
printers is on each of their boards, as the same item with the same count.

**Why this priority**: it keeps each board about its own printer without anything being entered twice. The
desks are useful without it.

**Independent Test**: with a P2S and an A1, add a part that fits both and one that fits only the A1, and read
both boards. Use one up at one desk and check the count at the other.

**Acceptance Scenarios**:

1. **Given** a P2S and an A1, **When** the owner has glue sticks, which fit both, **Then** they are on both
   boards, and using one up lowers the count on both.
2. **Given** the same printers, **When** the owner has an A1 hotend, **Then** it is on the A1's board and not
   on the P2S's.
3. **Given** a plate that fits both and is on the P2S, **When** the owner looks at the A1's board, **Then** the
   plate is there and says it's on the P2S.
4. **Given** an accessory whose fit isn't known, such as another brand's, **When** either board is opened,
   **Then** it is there. The owner can say which printers it's for, and it then leaves the others' boards.
5. **Given** a hotend that fits none of the printers set up, **When** any board is opened, **Then** it is there
   and says which printer it's for.
6. **Given** the A1's desk in front, **When** the owner opens "Add accessory", **Then** it offers what fits
   the A1.

---

### User Story 4 - Upkeep for each printer (Priority: P2)

Each printer has its own maintenance list, worked out from its own prints.

**Why this priority**: a job marked done on one printer must not hide that it's due on another.

**Independent Test**: with two printers of the same model, mark a job done on one and check the other's list.

**Acceptance Scenarios**:

1. **Given** two P2S printers, **When** the owner marks the rods as oiled at one desk, **Then** the job stays
   as it was at the other.
2. **Given** one printer prints 100 hours and the other none, **When** both lists are opened, **Then** only the
   first counts those hours.

---

### User Story 5 - Change or remove a printer (Priority: P3)

The owner renames a printer, changes its connection, or removes one they no longer have.

**Why this priority**: needed sooner or later, but not to get value from a second printer.

**Independent Test**: add a printer, print with it, remove it, and check that spools, history and accessories
are still there. Add it back.

**Acceptance Scenarios**:

1. **Given** two printers, **When** the owner removes one, **Then** printshop says what will happen and asks
   first. Its desk then goes, and spools, prints, accessories and notes stay.
2. **Given** a printer that was removed, **When** it is added again, **Then** its upkeep and what was on it come
   back.
3. **Given** two P2S printers, **When** the second is added, **Then** the two have names that tell them apart,
   which the owner can change.
4. **Given** the owner changes one printer's connection, **When** it is saved, **Then** the others stay
   connected throughout.

---

### User Story 6 - Try it in the demo (Priority: P3)

A demo visitor adds a second printer and moves between the desks.

**Why this priority**: the demo is where the owner tries changes, and there is only one real printer here.

**Independent Test**: in the demo, add printers of the same and of different models, and go through stories
1 to 5.

**Acceptance Scenarios**:

1. **Given** the demo, **When** the visitor adds a printer, **Then** it gets a desk with its own made-up print
   and spools, and the first desk is unchanged.

---

### Edge Cases

- One printer is off or can't be reached: its desk says so, as today. The others are unaffected, and where
  desks are switched it shows as not connected.
- The same printer is added twice, known by its serial number: the wizard says it's already there and offers
  to change its connection instead.
- A printer added without connecting it gets a desk that says it isn't connected.
- The wizard finds another model than the one picked while adding: that model is used for the new printer, and
  the printers already there keep theirs.
- Two printers report the same spool: it can only be in one place, so the newest change counts. A printer
  that merely repeats an old report doesn't take it back.
- A printer that is off still counts the spools it last reported as loaded, until another printer reports them.
- A spool on the edge or run out is asked about once, not once per printer, and only when the print that used
  it is over.
- With two of an item, such as two identical plates, one can be on each printer. With one, putting it on a
  printer takes it off the other.
- An AMS unit is in use on one printer at a time. One in storage is shown at the desks of printers that take it.
- A printer with a rack starts with the minimal desk while another starts with the standard one, so switching
  desks can change the look. A look chosen in Settings applies to all desks on that device.
- With more printers than fit in a row, all can still be reached on a phone, without the page scrolling sideways.
- The desk last used on a device belongs to a printer since removed: the first printer's desk opens.
- Two prints of the same file at once on two printers are two prints, in history, usage and on the project.
- Old prints that don't say which printer made them stay with the printer they count toward today.
- Guests can switch desks too. A secret project's print is as hidden there as on the desk.
- The browser tab shows the print of the desk in front. If that printer isn't printing, it shows another's that is.

## Requirements *(mandatory)*

### Functional Requirements

**Printers and setup**

- **FR-001**: An installation MUST be able to have any number of printers, of the same or different models,
  with no set maximum.
- **FR-002**: The setup wizard MUST let the owner add a printer, choose which one to change, and rename or
  remove one. The Bambu account MUST be asked for once, not for each printer.
- **FR-003**: Every printer MUST have a name. It MUST start as the model's, made distinct when there are two
  of a model.
- **FR-004**: The same printer MUST NOT be added twice.
- **FR-005**: Removing a printer MUST be confirmed first, and MUST NOT delete spools, prints, accessories,
  notes or upkeep records.
- **FR-006**: All connected printers MUST be followed at the same time. A fault with one MUST NOT affect
  another.

**Desks**

- **FR-007**: Each printer MUST have its own desk, showing only its own print, slots, readings and warnings.
- **FR-007a**: Everything on the Equipment tab MUST be that of the desk at the top, and the two MUST change
  together, never showing two printers at once.
- **FR-008**: With two or more printers, the page MUST have a way to go from any desk to any other, from every
  tab, by touch, mouse and keyboard. With one, it MUST NOT be shown.
- **FR-009**: Where desks are switched, each printer's name and state MUST be shown: printing with its
  progress, finished, stopped or failed, idle, or not connected.
- **FR-010**: Each device MUST open at the desk last used on it. printshop MUST NOT change desks by itself,
  except to show one just added or when the one in front is removed.
- **FR-011**: Both the standard and the minimal desk MUST offer the same switching and information.
- **FR-012**: Movement between desks MUST follow the motion settings.

**Filament and prints**

- **FR-013**: All printers MUST share one library of spools, the same at every desk.
- **FR-014**: Filament used MUST come off the spool that was in the slot of the printer that used it, also
  when several print at once.
- **FR-015**: A loaded spool MUST show its printer as well as its slot when there are two or more printers,
  and MUST NOT be shown as loaded in more than one place.
- **FR-016**: A spool picked by hand for a slot MUST apply to that printer's slot only.
- **FR-017**: Every new print MUST be recorded with the printer that made it. History, projects and filament
  used MUST cover all printers.

**Accessories**

- **FR-018**: The board MUST show the accessories that fit the printer whose desk is in front, and leave out
  those that fit only other printers that are set up.
- **FR-019**: An accessory that fits several printers MUST be one item with one count, on each of their boards.
  A change at one desk MUST show at the others.
- **FR-020**: An accessory in use on another printer MUST say which one.
- **FR-021**: An accessory whose fit isn't known MUST be on every board. The owner MUST be able to set which
  printers an accessory is for.
- **FR-022**: An accessory that fits none of the printers set up MUST be on every board, labeled with what it
  is for.
- **FR-023**: Putting an accessory on a printer MUST only take off what was on that printer, and MUST NOT
  put more of it in use than there are.
- **FR-024**: "Add accessory" and the starter kit MUST go by the desk in front. An imported order MUST accept
  what fits any of the printers.

**Upkeep**

- **FR-025**: Each printer MUST have its own maintenance list, records and hours, also when two are of the
  same model. Spares a job needs MUST be counted from the shared accessories that fit.

**Existing installations and the rest**

- **FR-026**: An existing installation MUST keep working after an update with nothing to do and nothing lost,
  and look the same until a second printer is added.
- **FR-027**: Guests MUST be able to look at every desk and change nothing. What is hidden from them today
  MUST stay hidden for every printer, including where desks are switched.
- **FR-028**: Every printer MUST be sent nothing but a status request.
- **FR-029**: The README, manual and demo MUST cover several printers.

### Key Entities

- **Printer**: a model, a name, a connection, the AMS units and accessories in use on it, and its upkeep
  records. Known by its serial number once connected.
- **Desk**: the view of one printer. There is one for each.
- **Accessory**: one item with one count, the printers it fits, and where it is in use.
- **Slot**: a place for a spool in one printer's AMS. The same slot number on two printers is two slots.
- **Print**: a job with the printer that made it and the spools it used.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner with one printer set up has a second one on its own desk in under 5 minutes, using only
  the wizard.
- **SC-002**: Any desk is at most two taps or clicks away from any other, on a phone too.
- **SC-003**: Which printers are printing, and how far along each is, can be read from any desk without
  switching.
- **SC-004**: After prints that overlap on two printers, every spool's weight has gone down by what its own
  printer or Bambu reports, and no other spool's has changed.
- **SC-005**: On every board, each accessory that is known to fit is there, and none that fits only another
  printer that is set up. This holds for every pair of supported models.
- **SC-006**: An installation with one printer shows the same spools, equipment, upkeep, history and looks
  before and after the update.
- **SC-007**: Adding a printer and removing it again leaves the spools, prints and accessories that were there
  before as they were.
- **SC-008**: With four printers, the page opens and changes desks as quickly as it does with one, as far as a
  person can tell.

## Assumptions

- Only a P2S is here to test with. Two printers at once are tried with made-up reports and in the demo. The
  person who has both an H3C and a P3C may be able to confirm it on real ones.
- Past 5 printers nothing is refused. The page only has to look right with up to 5.
- All printers are on the home network printshop runs in, and belong to one owner with one Bambu account.
- Compatibility goes by what printshop already knows: hotend groups, plate sizes, tools, the AMS units a
  printer takes, and which printers Bambu sells a part for. Where Bambu doesn't say, the fit counts as unknown.
- The Filament and Projects tabs aren't filtered by desk.
- The tray switches the desk, not the page below it, so it isn't a second level of navigation on a tab. The
  finished look is still shown on the demo and approved before it lands.
- Replacing one printer with another model still works as it does today, beside adding one.
- Sending prints, choosing a printer for a job, and a view of all printers side by side are out of scope.
- Tracking spools that feed past an AMS stays out of scope, as before.
