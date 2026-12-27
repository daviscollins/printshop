# Feature Specification: Bambu Lab X2D Support

**Feature Branch**: `004-x2d-support`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "Lets do X2D support, shouldn't be too bad it's really just another nozzle right?"

## Clarifications

### Session 2026-12-27

- Q: With two hotends fitted, what says which is on which nozzle? → A: The printer's report only. The "On the printer now" line names main and auxiliary; hotends on the pegboard are marked as on the printer, with no side.
- Q: What nozzle temperature does the printer panel show on an X2D? → A: Both, labeled main and auxiliary, whichever is printing.
- Q: Bambu's maintenance page, box contents and spare parts list must come from the owner. How does planning treat them? → A: The owner sends them before planning.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect an X2D and track it (Priority: P1)

An X2D owner picks it in the setup wizard, connects it, says which AMS they have, and then sees
the loaded spools, the running print and the printer's readings.

**Why this priority**: without it an X2D owner gets nothing.

**Independent Test**: with made-up reports of an X2D, set up, check the slots and print progress,
and check that filament used comes off the right spools.

**Acceptance Scenarios**:

1. **Given** the wizard, **When** the owner picks X2D, **Then** it is tagged "Beta" and the boxed
   AMS units are offered, not the AMS lite.
2. **Given** a connected X2D, **When** a print runs on both nozzles, **Then** its progress shows
   and filament used comes off the right spools.
3. **Given** an X2D's serial number with another printer picked, **When** the owner connects,
   **Then** the wizard says it found an X2D and saves that.
4. **Given** an X2D, **When** the printer is shown, **Then** it is named X2D and drawn like a P2S
   with a darker body.

---

### User Story 2 - See both nozzles (Priority: P2)

The owner sees what is on each nozzle, main and auxiliary, and which AMS feeds which.

**Why this priority**: spools are tracked without it, but the page would describe a two-nozzle
printer as having one, or show the wrong nozzle's size and temperature.

**Independent Test**: with reports of different nozzles on each side and an AMS on each, read the
printer panel and the Equipment tab.

**Acceptance Scenarios**:

1. **Given** the printer reports two different nozzles, **When** the owner opens Equipment,
   **Then** the "On the printer now" line gives each one's size and material, named main or
   auxiliary.
2. **Given** an AMS on each nozzle, **When** the owner looks at the slots, **Then** each AMS says
   which nozzle it feeds.
3. **Given** a print switching between nozzles, **When** the owner reads the printer panel,
   **Then** both temperatures are there, labeled main and auxiliary, whichever is printing.
4. **Given** a report that doesn't say which nozzle an AMS feeds, **When** it is shown, **Then**
   no nozzle is named for it.

---

### User Story 3 - Equipment and upkeep that fit an X2D (Priority: P3)

The hotends, starter kit, "Add accessory", order import and maintenance list are the X2D's.

**Why this priority**: tracking works without it.

**Independent Test**: with an X2D, add what came in the box, fit two hotends, import an order with
X2D parts, then switch to a P2S and back.

**Acceptance Scenarios**:

1. **Given** an X2D, **When** the owner puts a second hotend on the printer, **Then** the first
   stays on, and a third takes the place of one of them.
2. **Given** an X2D, **When** the owner adds what came with the printer, **Then** the list matches
   its box.
3. **Given** an X2D, **When** the owner opens maintenance, **Then** every job is one for the X2D,
   both nozzles included, or is marked as printshop's suggestion.

---

### User Story 4 - See an X2D in the demo (Priority: P4)

A demo visitor picks X2D in a fresh start and sees what an X2D owner would.

**Why this priority**: it is where X2D support is tried, as there is no X2D.

**Independent Test**: in the demo, finish the wizard as an X2D, and go back.

**Acceptance Scenarios**:

1. **Given** the demo's wizard, **When** the visitor picks X2D, **Then** the desk and Equipment
   tab show two nozzles and their AMS units, and the filled demo is unchanged on returning.

---

### Edge Cases

- Two AMS units of different kinds, both on one nozzle or one on each, are all shown.
- An AMS moved to the other nozzle shows the new one, and its spools keep their weights.
- An AMS joined to both nozzles through a Filament Track Switch is shown as feeding both, if the
  printer says so.
- A nozzle with nothing fitted, or one the printer doesn't describe, is left out, not guessed.
- Switching between P2S and X2D: AMS units stay in use, plates go as on any change of printer,
  and one hotend stays on. Going to a P2S, the second hotend comes off and is kept, and comes
  back on switching back.
- An A1 or P1S hotend is never counted as an X2D's.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: printshop MUST support an installation with one X2D, and tag it "Beta".
- **FR-002**: The wizard MUST tell an X2D from the other printers by what the printer says, and
  describe where its connection details are.
- **FR-003**: The X2D MUST take the AMS 2 Pro, AMS and AMS HT, in any number and mix on either
  nozzle that the printer reports.
- **FR-004**: Spools, the running print, print history and printer hours MUST work as on a P2S.
- **FR-005**: The size, material and temperature of each nozzle MUST be shown as that nozzle's.
  The printer panel MUST show both temperatures at once.
- **FR-006**: Each AMS MUST show which nozzle it feeds when the printer says so.
- **FR-007**: An X2D MUST hold two hotends of one size at once, and putting on another size MUST take
  the others off. Other printers keep one. A hotend on the
  pegboard records no side; which nozzle is which comes from the printer's report alone.
- **FR-008**: The starter kit, "Add accessory", order import and maintenance list MUST follow
  what fits the X2D, with printshop's own suggestions saying so.
- **FR-009**: The X2D's name and drawing MUST be as simple as the others, with no logo or
  lettering.
- **FR-010**: Existing P2S, P1S, A1 and A1 mini installations MUST keep working with nothing to
  do and nothing lost, and look the same.
- **FR-011**: printshop MUST only read from an X2D.
- **FR-012**: The README, manual and demo MUST name the X2D as supported, in beta.

### Key Entities

- **Printer model**: now also X2D, which has two nozzles.
- **Nozzle**: main or auxiliary, with its own size, material and temperature.
- **AMS unit**: now also which nozzle it feeds, or both, where known.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An X2D owner gets from a fresh install to seeing loaded spools in under 10 minutes,
  using only the wizard's instructions.
- **SC-002**: On an X2D, no screen calls it another model, shows one nozzle's details as the
  other's, offers a part that doesn't fit, or shows a job for something it lacks.
- **SC-003**: Every X2D maintenance job agrees with Bambu's guidance or is marked as printshop's
  suggestion.
- **SC-004**: Other printers' installations show the same spools, equipment, upkeep and history
  before and after.

## Assumptions

- There is no X2D to test with, so it ships tagged "Beta", with the README asking owners to help.
  How it reports two nozzles is known from Bambu Studio's code, community projects and H2D
  captures, not from an X2D seen here.
- As for the other printers, an AMS is required and external spools aren't tracked. So a support
  spool hung outside for the auxiliary nozzle isn't counted. Tracking the external holder, on the
  X2D, P2S and the rest, gets its own spec later.
- The X2D takes the same 256 mm plates and the same hotends as the P2S, as Bambu's store lists
  them. That a hotend fits either nozzle comes from third-party sources.
- On an X2D the main nozzle is the left one. printshop calls them main and auxiliary.
- Its serial numbers start with 20P, from community sources.
- Bambu's documentation refuses automated reading. The owner has given the maintenance page, box
  contents and store listings, noted in [bambu-notes.md](bambu-notes.md).
- Setup still asks for one kind of AMS; others are found when the printer reports them.
- The drawing follows the owner's picture, which isn't put in the repository: the P2S's shape
  and screen at the top left, in a darker grey with darker glass.
- H2 series printers are out of scope.
- The filled demo stays a P2S.
