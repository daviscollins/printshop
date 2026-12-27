# Feature Specification: Bambu Lab A1 and AMS lite Support

**Feature Branch**: `002-a1-support`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "Let's add support for the A1 printer next, this will also require
support for the AMS Lite" (with Bambu's product pictures of the A1, the A1 with an AMS lite, and
the AMS lite from the front and from an angle)

## Clarifications

### Session 2026-12-26

- Q: Should an A1 without any AMS be supported? → A: No, an AMS is required, as for the other
  models. Without one, filament wouldn't stay up to date on its own, and keeping it by hand
  would make printshop a chore instead of a tool.
- Q: How should the AMS lite's four spools look on the desk? → A: Like the real stand: a central
  arm with two spools on each side, slots 1 and 2 on the left and 3 and 4 on the right.
- Q: Which mockup should the desk follow? → A: The stand seen from the front, drawn as lifelike
  as the rest of the desk, with each spool's details beside it, on its own side of the stand
  ([mockup](mockup-c.html)).
- Q: What should the desk call each AMS? → A: By what it is: AMS 2 Pro, AMS, AMS HT or AMS lite.
- Q: What should "Add accessory" offer? → A: Only what fits. Each printer and AMS has its own
  list of hotends, plates and spares, and the P1S and P2S lists are corrected the same way.
- Q: Should spares that differ by printer be counted separately? → A: Not yet. Several printers
  are an edge case for now, but nothing should make it hard later.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect an A1 with an AMS lite and track it (Priority: P1)

An A1 owner picks A1 in the setup wizard, is told where to find the connection details on their
own printer, says they have an AMS lite, and then sees the four loaded spools and the running
print, as P2S and P1S owners do.

**Why this priority**: without this an A1 owner gets nothing. With it, printshop is useful.

**Independent Test**: set up against an A1 with an AMS lite (or made-up reports of one) and
check the loaded slots, remaining filament, print progress and time left.

**Acceptance Scenarios**:

1. **Given** the wizard, **When** the owner picks A1, **Then** the instructions match the A1's
   own screen, and the AMS lite is offered.
2. **Given** a connected A1 with an AMS lite, **When** a print runs, **Then** its name,
   progress, layers and time left show, and filament used comes off the right spools.
3. **Given** a Bambu spool with a tag in an AMS lite slot, **When** the printer reports it,
   **Then** it is matched to a spool on the shelf as in other AMS units.
4. **Given** an AMS lite slot holding a spool without a tag, **When** the owner picks the spool
   for that slot, **Then** the choice stays until the slot is emptied.
5. **Given** a reading the A1 or AMS lite doesn't have (chamber temperature, AMS humidity,
   AMS temperature, drying), **When** the page shows the printer, **Then** it is left out, with
   no blank, zero or error in its place.
6. **Given** an AMS lite that was never listed, **When** the printer reports it, **Then** it is
   added to the equipment as an AMS lite, not as another AMS.
7. **Given** the wizard, **When** the owner picks P2S or P1S, **Then** the AMS lite is not
   offered.

---

### User Story 2 - Upkeep that is right for an A1 and an AMS lite (Priority: P2)

The maintenance list gives an A1 owner the A1's jobs, intervals, instructions and spares.

**Why this priority**: the A1 is an open printer that moves its bed, with rails where the others
have rods, and its AMS lite has no desiccant. Another model's advice would be wrong and could
harm it.

**Independent Test**: with an A1 and AMS lite, read every job and compare it with Bambu's
guidance for them.

**Acceptance Scenarios**:

1. **Given** an A1, **When** the owner opens maintenance, **Then** every job is one Bambu gives
   for the A1 or AMS lite (or is marked as printshop's suggestion), and none mentions rods,
   chamber fans or a purge chute it doesn't have.
2. **Given** an A1 with only an AMS lite, **When** maintenance is shown, **Then** there is no
   desiccant job.
3. **Given** a P2S or P1S installation, **When** the update is installed, **Then** its jobs,
   intervals and record of what was done are unchanged.

---

### User Story 3 - An A1 and an AMS lite on the desk and in equipment (Priority: P3)

The desk, the Equipment tab, the accessory list and order import show an A1, an AMS lite and the
things that fit them.

**Why this priority**: tracking and upkeep work without it, but the page would show the wrong
hardware and offer parts that don't fit.

**Independent Test**: with an A1 and AMS lite, look at the desk and the Equipment tab, add what
came in the box, add an accessory and import an order.

**Acceptance Scenarios**:

1. **Given** an A1, **When** the printer is shown, **Then** it is named and drawn as an A1: an
   open frame with the bed in front, with no enclosure.
2. **Given** an AMS lite, **When** it is shown, **Then** it is drawn as one: a stand beside the
   printer, seen from the front, with four open spools, two to a side, its slots numbered as on
   the real unit, and no box or lid.
3. **Given** loaded AMS lite slots, **When** the desk is shown, on a phone as on a computer,
   **Then** they stand as on the real unit, slots 1 and 2 on the left and 3 and 4 on the right,
   each spool's details are beside it on its own side of the stand, and each spool's color and fill level can be told apart and each can be picked as in other
   AMS units.
4. **Given** an A1, **When** the owner adds what came with the printer, **Then** the list matches
   the A1 box, including its stock plate and hotend, apart from what isn't tracked (see Assumptions).
5. **Given** any supported printer, **When** the owner adds an accessory, **Then** the hotends,
   plates, spares and printer offered are only those that fit it and its AMS units.
6. **Given** any connected AMS, **When** the desk is shown, **Then** its name says what it is:
   an AMS 2 Pro is never called just "AMS". Two of the same kind are told apart by number.
7. **Given** an imported order with an AMS lite or A1 parts, **When** it is reviewed, **Then**
   they are recognized, and parts for other printers only are flagged.

---

### User Story 4 - An A1 with the other AMS units (Priority: P4)

An A1 owner who uses an AMS, AMS 2 Pro or AMS HT through Bambu's A1 AMS hub picks that in the
wizard and tracks it.

**Why this priority**: it is a less common setup, and those units already work in printshop.

**Independent Test**: with an A1 and made-up reports of an AMS 2 Pro, set up, check the slots,
then add an AMS HT.

**Acceptance Scenarios**:

1. **Given** the wizard with A1 picked, **When** the owner chooses their AMS, **Then** AMS lite,
   AMS 2 Pro, AMS and AMS HT are offered.
2. **Given** an A1 with an AMS 2 Pro, **When** it is connected, **Then** slots and readings work
   as on a P2S, and its desiccant job is listed.

---

### User Story 5 - See an A1 in the demo (Priority: P5)

A demo visitor picks A1 in the fresh start's wizard and sees an A1 with an AMS lite.

**Why this priority**: it shows A1 owners what they would get, and it is where the drawings and
screens are tried, as there is no A1 to try them on.

**Independent Test**: in the demo, start fresh, finish the wizard for an A1, and return to the
filled demo.

**Acceptance Scenarios**:

1. **Given** the demo's wizard, **When** the visitor picks A1, **Then** it shows an A1 with an
   AMS lite and a few made-up loaded spools.

---

### Edge Cases

- An A1 mini is connected: the wizard says it isn't supported, and does not take it for an A1.
- The owner has an A1 and no AMS: the wizard says printshop needs an AMS lite or another AMS,
  and does not offer to go on without one.
- The A1 reports only what changed since its last report: nothing already known is lost.
- The owner changes the model to or from an A1: an AMS unit the new printer can't take (an AMS
  lite on a P2S or P1S) is kept, moved to storage and not counted as loaded; switching back
  brings it back. Spools, projects, history and other equipment stay as they are today on a
  change of model.
- The connected printer reports another AMS than the one picked: the reported one is listed.
- A wished-for or ordered AMS lite arrives and is connected: that entry is used, not doubled.
- Spools on an AMS lite stand open to the air: nothing claims they are kept dry there.
- A project file sliced for another printer is opened on an A1 installation: it opens and names
  the printer it was sliced for.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: printshop MUST support an installation with one A1, in addition to one P2S or P1S.
- **FR-002**: The setup wizard MUST offer the A1, with connection help that describes its screen,
  and MUST tell an A1 from an A1 mini and the other models by what the printer says.
- **FR-003**: printshop MUST support the AMS lite as an AMS: four slots, tag reading, hand-picked
  spools, remaining filament, filament used per print, and being added to equipment when seen.
- **FR-004**: Which AMS units are offered MUST follow the printer: AMS lite, AMS 2 Pro, AMS and
  AMS HT for an A1; no AMS lite for a P2S or P1S. An AMS lite and another kind MUST NOT be
  treated as connected to one printer at once.
- **FR-005**: Running print, print history and printer hours MUST work on an A1 as on the others.
- **FR-006**: Readings the printer or AMS does not report MUST be left out.
- **FR-007**: The maintenance list MUST follow the printer and the AMS units in use: jobs,
  intervals, instructions and spares, following Bambu's guidance, with anything that is
  printshop's own suggestion saying so.
- **FR-008**: The A1's and AMS lite's names and drawings MUST be true to the real hardware, with
  no logo or model lettering on the drawings. Equipment drawings stay as simple as the existing
  ones; the desk is as lifelike as the rest of the desk.
- **FR-009**: The starter kit, accessory list, hotend choices and order import MUST follow the
  A1, and MUST know the AMS lite and its spares.
- **FR-016**: "Add accessory" MUST offer, on every printer model, only the hotends, plates,
  spares and printer that fit it and its AMS units. Accessories already recorded MUST stay,
  whether or not they would be offered now.
- **FR-010**: printshop MUST only read from an A1.
- **FR-011**: On a change of model, AMS units the new printer can't take MUST be kept, shown in
  storage, and restored on switching back.
- **FR-012**: Existing P2S and P1S installations MUST keep working after the update with nothing
  to do and nothing lost or changed, apart from the AMS names on the desk (FR-015) and what "Add accessory" offers (FR-016). Printer hours
  also stop counting prints on the account that were made on an A1, which until now counted
  because the A1 was unknown.
- **FR-013**: The demo's wizard MUST offer the A1 and play it out with made-up data.
- **FR-014**: The manual and README MUST name the A1 and AMS lite as supported, and say that
  neither has been tried on real hardware.
- **FR-015**: The desk MUST name each connected AMS by its kind, on every printer model,
  numbering them only to tell two of one kind apart. One whose kind the printer doesn't say is
  called "AMS".
- **FR-018**: An AMS the printer can't take MUST be kept in storage however it was added, and
  the owner told why.
- **FR-019**: Setup MUST say, for an A1, that the boxed AMS units need Bambu's A1 AMS Hub, and
  tag "Beta" every printer and AMS but the P2S and AMS 2 Pro.
- **FR-017**: A newly recorded spare that only fits certain printers MUST keep which printer it
  was recorded for. Spares are still counted by name, and nothing new is shown.

### Key Entities

- **Printer model**: now also A1. Decides name, drawing, connection help, readings, upkeep, box
  contents, hotends, fitting hardware and which AMS units it takes.
- **AMS unit**: now also AMS lite. Its kind decides slots, readings, upkeep, spares, drawing and
  which printers take it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An A1 owner gets from a fresh install to seeing loaded spools in under 10 minutes,
  using only the wizard's instructions.
- **SC-002**: On an A1 installation, no screen or message calls the printer or its parts another
  model, or shows a reading or job for something it doesn't have.
- **SC-003**: All four AMS lite slots show the right spool, color and remaining filament, and a
  print's filament comes off the slots it used.
- **SC-004**: Every A1 and AMS lite maintenance job agrees with Bambu's published guidance or is
  marked as printshop's suggestion.
- **SC-005**: A P2S or P1S installation shows the same spools, equipment, maintenance and history
  before and after the update.
- **SC-006**: The owner approves the A1 and AMS lite drawings, seen before and after, before they
  land.

## Assumptions

- There is no A1 or AMS lite to test with (the known hardware is a P2S), so A1 behavior is
  checked against made-up and published reports and documented as untried until someone confirms
  it.
- The A1 mini is out of scope. It is a different printer and can be added later.
- The A1 is also sold without an AMS. That setup is not supported, and the external spool holder
  is not tracked.
- The other AMS units on an A1 (through Bambu's A1 AMS hub) are included, since printshop
  already knows them. The hub and its drying adapter are not tracked as more than accessories.
- One printer per installation, as before.
- The pictures given with the request are the reference for the drawings. They are Bambu's and
  are not put in the repository.
- Other facts about the A1 and AMS lite come from public sources. Bambu's documentation refuses
  automated reading, so the maintenance jobs and connection help are to be checked by the owner
  before they ship, as is what comes in an AMS lite's box.
- The filled demo stays a P2S.
- Everything beyond a P2S with an AMS 2 Pro is beta until it has been tried on real hardware.
  Setup tags it "Beta" without saying why; the README asks owners to help test.
- From Bambu's "What's in the box" and filament compatibility pictures, given by the owner: the
  A1 comes with a purge wiper, a spool holder, one PTFE tube, a textured PEI plate, filament
  samples and a preinstalled 0.4 mm stainless steel hotend. Its hotends include 0.2 mm
  stainless steel and 0.4, 0.6 and 0.8 mm hardened steel. The spool holder and the
  filament samples are not tracked.
