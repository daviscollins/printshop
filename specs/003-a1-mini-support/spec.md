# Feature Specification: Bambu Lab A1 mini Support

**Feature Branch**: `003-a1-mini-support`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "Lets knock out the A1 mini"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect an A1 mini and track it (Priority: P1)

An A1 mini owner picks it in the setup wizard, is told where to find the connection details,
says which AMS they have, and then sees the loaded spools and the running print, with upkeep and
drawings that are the mini's own.

**Why this priority**: without it a mini owner gets nothing. It is never offered with another
printer's upkeep or drawing.

**Independent Test**: with made-up reports of a mini, set up, check the slots and print progress,
and read the maintenance list.

**Acceptance Scenarios**:

1. **Given** the wizard, **When** the owner picks A1 mini, **Then** it is tagged "Beta", the
   instructions are for its screen, and the AMS lite and the other AMS units are offered.
2. **Given** a connected A1 mini with an AMS lite, **When** a print runs, **Then** its progress
   shows and filament used comes off the right spools.
3. **Given** a mini's serial number with another printer picked, **When** the owner connects,
   **Then** the wizard says it found an A1 mini and saves that.
4. **Given** an A1 mini, **When** the owner opens maintenance, **Then** every job is one for the
   mini, or is marked as printshop's suggestion.
5. **Given** an A1 mini, **When** the printer is shown, **Then** it is named and drawn as one:
   small and open, with a single upright and an arm reaching out from it.

---

### User Story 2 - Only what fits a mini (Priority: P2)

The accessory list, starter kit and order import know which things are the mini's: above all its
smaller build plates and its own nozzle wiper.

**Why this priority**: tracking works without it, but a mini owner would be offered, and counted
as owning, parts that don't fit.

**Independent Test**: with a mini, add what came in the box, add a plate and a wiper, import an
order for mini and A1 parts, then switch to an A1 and back.

**Acceptance Scenarios**:

1. **Given** an A1 mini, **When** the owner adds what came with the printer, **Then** the list
   matches its box.
2. **Given** an A1 mini, **When** the owner adds a plate or spare, **Then** only those that fit
   it are offered.
3. **Given** plates owned for a 256 mm printer, **When** the owner switches to a mini, **Then**
   they are kept off it and not counted as the mini's plates.
4. **Given** an imported order line for the A1 mini, **When** a mini owner reviews it, **Then**
   it is not flagged, and on an A1 it is.

---

### User Story 3 - See an A1 mini in the demo (Priority: P3)

A demo visitor picks A1 mini in a fresh start and sees what a mini owner would.

**Why this priority**: it is where the mini's drawings are looked at, as there is no mini.

**Independent Test**: in the demo, start fresh, finish the wizard as a mini, and go back.

**Acceptance Scenarios**:

1. **Given** the demo's wizard, **When** the visitor picks A1 mini with an AMS lite, **Then** the
   desk and Equipment tab show a mini, and the filled demo is unchanged on returning.

---

### Edge Cases

- A part named "A1 mini" is never taken for an A1 part, or the reverse; one for the whole "A1
  series" fits both.
- Switching between A1 and A1 mini: AMS units, including the lite, stay in use; hotends, which
  both take, stay on; plates and wipers that don't fit come off and come back on switching back.
- The mini has no AMS: setup says one is needed, as for the others.
- A project too big for the mini still opens; nothing claims it fits.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: printshop MUST support an installation with one A1 mini, and tag it "Beta".
- **FR-002**: The wizard MUST tell an A1 mini from an A1 by what the printer says, and describe
  where its connection details are.
- **FR-003**: The mini MUST take the same AMS units as the A1, with the same rules, including
  Bambu's hub for the boxed ones.
- **FR-004**: Spools, the running print, print history and printer hours MUST work as on an A1,
  and readings the mini lacks MUST be left out.
- **FR-005**: The maintenance list MUST follow Bambu's guidance for the A1 mini, with
  printshop's own suggestions saying so.
- **FR-006**: The mini's name and drawings, on the Equipment tab, MUST be true to it and as
  simple as the others, with no logo or lettering.
- **FR-007**: The starter kit, "Add accessory" and order import MUST follow what fits the mini.
- **FR-008**: A build plate MUST record which printers it fits where sizes differ, and a plate
  of one size MUST NOT be counted or put on as another's. Plates saved before this are 256 mm.
- **FR-009**: Existing P2S, P1S and A1 installations MUST keep working with nothing to do and
  nothing lost, apart from the A1 fixes (FR-012, FR-013). Printer hours of others MUST NOT count a mini's prints.
- **FR-010**: printshop MUST only read from an A1 mini.
- **FR-011**: The README, manual and demo MUST name the A1 mini as supported, in beta.
- **FR-012**: The A1's starter kit MUST list what its packing list does: purge wiper, PTFE
  tube, unclogging pin, nozzle wiping pad, scraper, lubricant oil and grease, and with an AMS
  lite a spare filament cutter. What's already on the board MUST NOT be doubled.
- **FR-013**: The AMS lite's tube job MUST NOT give tube lengths, which differ between bundles.

### Key Entities

- **Printer model**: now also A1 mini.
- **Build plate**: now also records which printers it fits, where it matters.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A mini owner gets from a fresh install to seeing loaded spools in under 10
  minutes, using only the wizard's instructions.
- **SC-002**: On a mini installation, no screen calls it another model, offers a part that
  doesn't fit, or shows a job for something it lacks.
- **SC-003**: Every mini maintenance job agrees with Bambu's guidance or is marked as
  printshop's suggestion.
- **SC-004**: P2S, P1S and A1 installations show the same spools, equipment, upkeep and history
  before and after.

## Assumptions

- There is no A1 mini to test with, so it ships tagged "Beta", with the README asking owners to
  help test it.
- What was decided for the A1 holds: an AMS is required, the external spool holder isn't tracked,
  and setup says to try connecting with LAN Only off.
- The hotends, purge wiper, AMS lite and its spares are shared with the A1.
- Bambu's documentation refuses automated reading. The mini's maintenance page, box contents and
  spare parts list are to be given by the owner, as for the A1, before the jobs and lists are
  called confirmed.
- The X2D is out of scope; it comes next.
- The filled demo stays a P2S.
- The owner's pictures are the reference for the drawing, and aren't put in the repository:
  one upright on the right, the arm and print head reaching left from it, a small base with the
  screen at its front right, the bed to the left above it, and the filament tube arching from the
  head to the arm's right end. The AMS lite is the same as the A1's and stands beside it.
