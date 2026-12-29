# Feature Specification: Hours Already on the Printer

**Feature Branch**: `013-existing-hours`

**Created**: 2026-12-29

**Status**: Draft

**Input**: User description: "There's an feature request in an issue created by julz24 to allow for initial configuration of a printer's print history. It's a good idea, especially for those setting up a printer that's been used for a while. Expand on his spec by seeing if any of this can be automated away."

**From**: [issue 2](https://github.com/daviscollins/printshop/issues/2), which asks for an optional "Hours already on the
printer" field in setup, editable later in Settings.

## Words used here

- **Reading**: the total hours the printer shows on its own screen, typed in by the owner, and the moment it was entered.
- **Known prints**: the ones printshop has a record of, from the Bambu account's history or its own log.
- **Hours printed**: the total on the hour meter on the Equipment tab.

## What is wrong today

- Hours printed is the sum of the known prints. A printer that was in use before printshop, and isn't in a Bambu account's
  history, starts near zero. In the issue it showed 5.6 hours for a printer with 968.
- Nothing on the page lets the owner correct it. No release up to 1.5.0 changes this.
- Signing in to a Bambu account fills in much of it, but not prints the account never heard of, such as those made in LAN
  Only mode.

## What can be automated

| Part of the job | Automatic? | Why |
| --- | --- | --- |
| Getting the total from the printer | No | No total has been found in what the printer sends. It does send some upkeep counters, but they don't follow the hours printed. The Home Assistant integration for these printers also asks its users to type the total in. |
| Getting past prints from the Bambu account | Already is | Signing in brings them in. The account can't supply prints it doesn't know about. |
| Working out the difference | Yes | The owner types what the screen says, and never has to subtract anything. |
| Not counting older prints twice | Yes | The reading already contains every print made before it, so only printing after it is added. It doesn't matter when an older print is imported. |
| Knowing whether a reading is needed | Partly | printshop can show the total it found, so the owner only has to compare two numbers. It can't tell by itself that prints are missing. |
| Upkeep that goes by total hours | Yes | It follows from the reading, with nothing more to enter. |
| Reading the hours off a photo of the screen | Left out | Typing one number is quicker than taking and sending a photo. |
| Reading files stored on the printer | Left out | printshop may only ask the printer for its status. |

What's left for the owner is one number, typed once.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Enter the printer's hours (Priority: P1)

The owner reads the total on the printer's screen and types it into printshop. The hour meter shows that number, and goes up
from there as the printer prints.

**Why this priority**: it's what the issue asks for, and it helps those who already have printshop as well as new owners.

**Independent Test**: on a printer with 5.6 known hours, enter 968 in Settings. Check the meter, then finish a 2-hour print and
check it again.

**Acceptance Scenarios**:

1. **Given** known prints of 5.6 hours, **When** the owner enters 968, **Then** hours printed is 968.
2. **Given** that reading, **When** a print of 2 hours made after it ends, **Then** hours printed is 970.
3. **Given** a reading, **When** the meter is shown, **Then** this month, the number of prints, the share that finished, the
   filament used and the longest print are what they would be without it.
4. **Given** a reading, **When** the owner looks at the meter, **Then** the line under it says that the total comes from the
   printer's screen, and on what date.
5. **Given** a reading, **When** the owner enters a new one, **Then** the new one replaces it and counting goes on from then.
6. **Given** a reading, **When** the owner clears it, **Then** hours printed is the sum of the known prints again.
7. **Given** a guest, **When** they open the Equipment tab, **Then** they see the same total, and nothing to change it with.

---

### User Story 2 - Older prints are never counted twice (Priority: P1)

The owner enters a reading, and later signs in to a Bambu account that brings in months of older prints. The total stays right
without them doing anything.

**Why this priority**: otherwise the number goes wrong silently, when the owner is no longer thinking about it.

**Independent Test**: enter 968, then import a history with 300 hours of prints from before the reading and 4 from after it.

**Acceptance Scenarios**:

1. **Given** a reading of 968, **When** 300 hours of older prints are imported, **Then** hours printed stays 968, and the
   number of prints, filament used and longest print take them in as they do today.
2. **Given** a reading of 968, **When** prints made after it come in from the account late, **Then** their hours are added once.
3. **Given** a print was running when the reading was entered, **When** it ends, **Then** only its time after the reading is
   added.

---

### User Story 3 - Asked during setup, with what printshop already found (Priority: P2)

At the end of setting up a printer, one optional step asks for the total on its screen. It shows the hours printshop has found
so far, so an owner whose number already matches can skip it at a glance.

**Why this priority**: it's when a new owner is most likely to have a used printer at hand. Without it the reading can still be
entered in Settings.

**Independent Test**: set up a printer without an account, with an account that has prints, and a second printer. Check what the
step says each time, and that skipping changes nothing.

**Acceptance Scenarios**:

1. **Given** a printer being added, **When** its connection and the account step are done or skipped, **Then** the last step asks
   for the hours already on it, and says where on that model's screen to find them.
2. **Given** the owner just signed in and 144 hours of prints were found, **When** the step opens, **Then** it says so, and
   that the step is optional.
3. **Given** the account's prints haven't arrived yet, **When** the step opens, **Then** it doesn't wait for them, and doesn't
   claim that none were found.
4. **Given** a brand-new printer, **When** the owner skips the step, **Then** nothing is saved and hours are counted as today.
5. **Given** a printer that already has a reading, **When** setup is run again to change its connection, **Then** the step isn't
   shown.

---

### User Story 4 - Upkeep that goes by total hours (Priority: P3)

A job that comes due after a number of printing hours takes the printer's earlier hours into account, so a filter that has run
for 1,300 hours isn't shown as new.

**Why this priority**: it goes beyond the issue, and today only the H3C and P3C have such a job: replacing the air filter
after 1440 hours. For them a wrong count can mean a filter that's used far too long.

**Independent Test**: on an H3C with nothing logged for the filter, enter 1,300 and check that 140 hours are left. Then mark it
as replaced and check that 1440 are.

**Acceptance Scenarios**:

1. **Given** a job by hours that was never marked as done, **When** a reading is entered, **Then** the job counts all hours
   printed, including those from before printshop.
2. **Given** that job, **When** the owner marks it as done, **Then** it counts from that date, as today.
3. **Given** jobs that go by days, by number of prints, or by how much is printed a day, **When** a reading is entered, **Then**
   none of their dates change.

### Edge Cases

- **The reading is lower than the known prints' hours.** The two are counted differently, so this can be right: known prints run
  from start to end, pauses included. It can also be a typing mistake. The page says both numbers and asks once. If the owner
  confirms, the printer's number is used.
- **It isn't a sensible number**: empty, negative, words, or more than 100,000. It's refused with a reason, and what was saved
  stays. A decimal point or comma and separators for thousands are understood, and an ambiguous number is refused.
- **printshop was off while the printer printed.** Prints it never hears of aren't added, so the total slowly falls behind the
  printer's. Entering a new reading puts it right.
- **Several printers.** Each has its own reading. A print made on one never adds to another's total.
- **The wrong model was picked.** Correcting it keeps the reading, since it's the same printer.
- **The printer is replaced by another**, of the same model or not. The new one doesn't take over the old one's reading. If the
  old one comes back, so does its reading.
- **The reading was entered before the printer was connected.** It stays when the connection is added.
- **A printer is deleted and added again.** Its reading comes back with its upkeep, and setup doesn't ask again.
- **The printer's screen shows no total**, or the owner can't find it. The step can be skipped, and Settings has it later.
- **An older printshop reads the data.** It ignores the reading, shows the sum as before, and doesn't remove it.

## Requirements *(mandatory)*

### Functional Requirements

**The reading**

- **FR-001**: The owner MUST be able to enter, replace and clear a reading for each printer, in Settings, at any time.
- **FR-002**: The owner MUST enter the total exactly as the printer shows it. They MUST NOT have to work out a difference.
- **FR-003**: The moment of entry MUST be saved with the reading.
- **FR-004**: Whole and decimal hours from 0 to 100,000 MUST be accepted. Anything else MUST be refused with a reason, leaving what
  was saved as it was.
- **FR-005**: A reading below the hours already known MUST be confirmed once before it's saved.
- **FR-006**: A reading MUST be kept with that printer's other data, survive updates and restarts, and be
  in the folder the owner backs up.
- **FR-007**: A reading MUST belong to one physical printer: kept when its model is corrected or it's deleted and added again,
  and not passed on to a printer that replaces it.

**Counting**

- **FR-008**: With a reading, hours printed MUST be the reading plus the printing done after it, including the running print.
- **FR-009**: Printing from before the reading MUST NOT add to hours printed, whenever printshop learns of it.
- **FR-010**: Without a reading, hours printed MUST be what it is today.
- **FR-011**: A reading MUST NOT change this month's hours, the daily average, the number of prints, the share that finished,
  filament used or the longest print. It MUST NOT add a print to any list.
- **FR-012**: A job by hours that was never marked as done MUST count all hours printed. No other job MAY change because of a
  reading.

**On the page**

- **FR-013**: Setup MUST offer the reading as its last step when a printer is added, optional and skippable like the others. It
  MUST NOT be offered for a printer that has one.
- **FR-014**: The step in setup MUST show the hours printshop knows of, and say when they're still being fetched.
- **FR-015**: They MUST say where that model shows its total. Where this hasn't been confirmed for a model, they MUST say only that
  it's in the printer's settings, and not guess a path.
- **FR-016**: The meter MUST say when its total starts from a reading, and its date, in one short line.
- **FR-017**: Only the owner may enter, change or clear a reading. Guests MUST see the total as they do today.
- **FR-018**: Owners who already have printshop MUST NOT be interrupted about this. It waits in Settings.
- **FR-019**: The demo MUST show the step and the setting, with made-up numbers.

**Limits**

- **FR-020**: The feature MUST NOT send the printer or Bambu anything they aren't sent today.

### Key Entities

- **Reading**: the hours, when they were entered, and the printer they belong to. A printer has one or none.
- **Hours printed**: worked out each time from the reading and the known prints, never saved as a total of its own.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Right after entering a reading, the meter shows the same number as the printer's screen.
- **SC-002**: With the number at hand, an owner enters it in under 30 seconds, typing nothing else.
- **SC-003**: Importing any number of older prints after a reading changes hours printed by 0.
- **SC-004**: After a month in which printshop saw every print, the meter is within 5% of the hours the printer's own total went up
  by.
- **SC-005**: For a printer without a reading, every number on the Equipment tab is the same as before this feature.
- **SC-006**: Skipping the step in setup takes one click.
- **SC-007**: julz24, or another owner of a printer that was already in use, confirms that their total is right.

## Assumptions

- The issue suggests saving the difference between the printer's total and the known prints. This saves the total and its date
  instead. The result on the first day is the same, and older prints that turn up later need no correction.
- The printer's own total counts time spent printing. Bambu's release notes say that for the P1 series and A1 mini it
  includes abnormal pauses. How it treats heating and a print that's still running isn't documented, so small differences are
  expected. The 5% in SC-004 is a target and hasn't been measured.
- The issue asks that only the total changes. Upkeep by hours (User Story 4) is added here on purpose, because it goes by that
  same total. It can be left out without affecting the rest.
- A job marked as done on a date before the reading counts only the known prints since then. How the earlier hours were spread
  over time isn't known, and isn't guessed.
- Where each model shows its total comes from Bambu's own screen guides, checked during planning. The A1 mini's is the guide for
  the A1 series.
- Out of scope: entering past prints one by one, an earlier number of prints or amount of filament, a date for the reading other
  than now, and reminders to enter a new one.
- How the step, the setting and the line under the meter look is settled with pictures on the demo, before anything lands.
