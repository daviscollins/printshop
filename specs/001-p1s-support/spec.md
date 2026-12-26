# Feature Specification: Bambu Lab P1S Support

**Feature Branch**: `001-p1s-support`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "Lets add support for out first printer other printer, the P1S. This
should be really easy because the P2S is largely the same exact printer but with a few QOL
features"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect a P1S and track it (Priority: P1)

A P1S owner sets up printshop, is told where to find the connection details on their own printer,
and then sees the loaded spools and the running print, as a P2S owner does.

**Why this priority**: without this a P1S owner gets nothing. With it alone, printshop is useful.

**Independent Test**: set up from nothing against a P1S (or a recording of what one reports) and
check the loaded slots, remaining filament, print progress and time left.

**Acceptance Scenarios**:

1. **Given** a new installation, **When** the owner runs setup with a P1S, **Then** the
   instructions match the P1S's own screens and the printer connects.
2. **Given** a connected P1S with an AMS or AMS 2 Pro, **When** a print runs, **Then** its name,
   progress, layers and time left show, and filament used comes off the right spools.
3. **Given** a reading the P1S doesn't report, **When** the page shows the printer, **Then** that
   reading is left out, with no blank, zero or error in its place.

---

### User Story 2 - Upkeep that is right for a P1S (Priority: P2)

The maintenance list gives a P1S owner the P1S's jobs, intervals and instructions.

**Why this priority**: the P2S has steel rods that are oiled. The P1S has carbon rods on one axis
that must not be lubricated. Showing P2S advice to a P1S owner could harm the printer.

**Independent Test**: with a P1S selected, read every maintenance job and compare it with Bambu's
guidance for the P1 series.

**Acceptance Scenarios**:

1. **Given** a P1S, **When** the owner opens maintenance, **Then** no job says to lubricate the
   carbon rods, and cleaning them is listed.
2. **Given** a P1S, **When** an interval or a source is stated, **Then** it is the P1S's, and the
   page never calls it the P2S's schedule.
3. **Given** a P2S installation, **When** the update is installed, **Then** its jobs, intervals
   and record of what was done are unchanged.

---

### User Story 3 - Equipment and pictures that are a P1S (Priority: P3)

The desk, the Equipment tab, the accessory list and order import show a P1S and the things that
fit it.

**Why this priority**: tracking and upkeep work without it, but the page would show the wrong
printer and offer parts that don't fit.

**Independent Test**: with a P1S, add what came in the box, add an accessory, import an order, and
look at the desk and the Equipment tab.

**Acceptance Scenarios**:

1. **Given** a P1S, **When** the printer is shown, **Then** it is named and drawn as a P1S.
2. **Given** a P1S, **When** the owner adds what came with the printer, **Then** the list matches
   the P1S box.
3. **Given** a P1S, **When** the owner adds an accessory, **Then** only hardware that fits a P1S
   is offered.
4. **Given** an imported order line meant only for other printers, **When** it is reviewed,
   **Then** the note names the owner's printer, so a P1S part is not flagged.

---

### Edge Cases

- A printer that is neither a P2S nor a P1S is connected: printshop says it is untested, and
  does not present another printer's maintenance as fact.
- The printer can't be identified: the owner can say which one it is.
- The printer is off, or was never connected: the printer already chosen is still shown.
- The owner replaces a P2S with a P1S: spools, projects and print history stay; upkeep done on
  the old machine does not count for the new one.
- The P1S reports only what changed since its last report: nothing already known is lost.
- An original AMS says less than an AMS 2 Pro (humidity, for one): what is missing is left out.
- A project file sliced for a P2S is opened on a P1S installation: it opens and names the
  printer it was sliced for.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: printshop MUST support an installation with one P2S or one P1S.
- **FR-002**: printshop MUST work out which of the two is connected without being told, and let
  the owner set it when it can't.
- **FR-003**: Setup and connection help MUST describe the screens of the owner's printer.
- **FR-004**: Loaded spools, remaining filament, the running print, print history and printer
  hours MUST work on a P1S as they do on a P2S, with an AMS or AMS 2 Pro.
- **FR-005**: Readings a printer does not report MUST be left out.
- **FR-006**: The maintenance list MUST be specific to the printer: jobs, intervals,
  instructions and the spares each job takes, following Bambu's guidance for that model.
- **FR-007**: The printer's name and picture MUST match the connected model everywhere it is
  shown.
- **FR-008**: The starter kit, the accessory list, nozzle and hotend wording and order import
  MUST follow the owner's printer.
- **FR-009**: An existing P2S installation MUST keep working after the update with nothing to do
  and nothing lost.
- **FR-010**: printshop MUST only read from a P1S, as from a P2S.
- **FR-011**: The manual, the README and setup requirements MUST say which printers are
  supported and whether each has been tried on real hardware.

### Key Entities

- **Printer model**: which printer an installation has, P2S or P1S. It decides the name,
  picture, maintenance list, box contents, accessories and connection help.
- **Maintenance record**: what was done and when, belonging to one physical printer.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A P1S owner gets from a fresh install to seeing loaded spools in under 10 minutes,
  using only the on-screen instructions.
- **SC-002**: On a P1S installation, no screen or message calls the printer or its parts a P2S.
- **SC-003**: Every P1S maintenance job agrees with Bambu's published guidance, with none
  telling the owner to lubricate the carbon rods.
- **SC-004**: An existing P2S installation shows the same spools, equipment, maintenance and
  history before and after the update.

## Assumptions

- One printer per installation. Several at once is a later feature.
- The other printers Bambu sells are out of scope.
- There is no P1S to test with (confirmed by the owner, 2026-12-26), so P1S behavior is checked against made-up and published
  reports, and documented as not yet tried on hardware until someone confirms it.
- Printing on the P1S uses the same 0.4 mm project files workflow; slicing settings are not
  converted between printers.
- The demo stays a P2S.
- The differences from the P2S are larger than convenience features: rods and their upkeep,
  the hotend, readings, screens and appearance. Details come from public sources and are to be
  confirmed against Bambu's documentation during planning.
