# Feature Specification: Bambu Lab P1S Support

**Feature Branch**: `001-p1s-support`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "Lets add support for out first printer other printer, the P1S. This
should be really easy because the P2S is largely the same exact printer but with a few QOL
features"

**Later input**: "we'll want to remove any printer specific config from the setup process and move
it into a setup wizard that lives in the app. That's where we should collect the printer model and
info to connect and define the 'default' printer (we're only supporting one printer for now, multi
printer workflows will wait until there's an actual user base for that use case)"

**Later input**: "In the demo we'll want to add the ability to trigger the fresh start state of the
app"

**Later input**: "Anything done to support the P1S should be forwards compatible with future printer
models that we'll add later" "To the extent that it makes sense that is"

## Clarifications

### Session 2026-12-26

- Q: Should the setup wizard also handle signing in to the Bambu account? → A: Yes, as an optional
  step in the wizard.
- Q: What shows for the printer when the wizard is skipped or the printer can't be reached? → A:
  The model can be picked and saved on its own; connection details can be added later.
- Q: What happens to the old printer and its installed parts when the model is changed? → A: They
  are kept and taken off the printer, and the new printer is added in their place.
- Q: Should the app say that P1S support is untried on real hardware? → A: No, only the manual and
  README say so.
- Q: May the owner save a model that the connected printer evidently is not? → A: No, the wizard
  says what it found and saves only the matching model.
- Q: Can the owner redo setup with the wizard? → A: Yes, the wizard can be run again at any time
  to redo setup.
- Q: When the owner switches back to an earlier model, do its kept parts go back on the printer?
  → A: Yes, the kept printer and the parts taken off it go back on.
- Q: What is on a printer of a model never used before? → A: That model's stock plate and hotend.
- Q: Should the demo's wizard let a visitor play through failures? → A: Yes, chosen by what is
  typed, with a hint in the demo.
- Q: Must the wizard ask which AMS there is? → A: Yes. A P1S is sold with either an AMS or an AMS 2
  Pro, and printshop needs an AMS.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Set up the printer in the app (Priority: P1)

A new owner installs printshop without being asked anything about a printer, opens it, and a
setup wizard asks which printer they have and how to connect to it. That printer becomes their
default printer.

**Why this priority**: it is the only way a printer gets connected, and where its model is known.

**Independent Test**: install from nothing, open the page, and finish the wizard for a P2S.

**Acceptance Scenarios**:

1. **Given** a new installation, **When** the owner runs the install, **Then** it asks nothing
   about a printer.
2. **Given** no printer is set up, **When** the owner opens printshop, **Then** the wizard offers
   itself and asks for the model, then that model's connection details.
3. **Given** the details are right, **When** the wizard tries them, **Then** it says the printer
   connected and saves it as the default printer.
4. **Given** the details are wrong or the printer is off, **When** the wizard tries them, **Then**
   it says what to check, keeps what was typed, saves the model but no broken connection.
5. **Given** the owner picks a model and leaves the connection for later, **When** they use
   printshop, **Then** maintenance, pictures, starter kit and hardware match that model. If they
   skip before picking one, those places offer the wizard and show no model's content.
6. **Given** a saved printer, **When** the owner redoes setup with the wizard, **Then** it starts
   from the current choices, and they can change the model, connection details or Bambu sign-in.
   The access code is never shown back, and leaving it empty keeps the saved one.
7. **Given** a guest, **When** they use printshop, **Then** they see neither the wizard nor any
   connection detail.
8. **Given** the wizard, **When** the owner reaches the Bambu account step, **Then** they can sign
   in with the emailed code, which brings in their filament library, or skip the step.
9. **Given** the owner is redoing setup, **When** they leave the wizard before finishing a step,
   **Then** what was saved for that step before stays as it was.

---

### User Story 2 - Connect a P1S and track it (Priority: P1)

A P1S owner picks P1S in the wizard, is told where to find the connection details on their own
printer, and then sees the loaded spools and the running print, as a P2S owner does.

**Why this priority**: without this a P1S owner gets nothing. With it, printshop is useful.

**Independent Test**: set up against a P1S (or a recording of what one reports) and check the
loaded slots, remaining filament, print progress and time left.

**Acceptance Scenarios**:

1. **Given** the wizard, **When** the owner picks P1S, **Then** the instructions match the P1S's
   own screens and the printer connects.
2. **Given** a connected P1S with an AMS or AMS 2 Pro, **When** a print runs, **Then** its name,
   progress, layers and time left show, and filament used comes off the right spools.
3. **Given** a reading the P1S doesn't report, **When** the page shows the printer, **Then** that
   reading is left out, with no blank, zero or error in its place.

---

### User Story 3 - Upkeep that is right for a P1S (Priority: P2)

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

### User Story 4 - Equipment and pictures that are a P1S (Priority: P3)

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

### User Story 5 - Try a fresh start in the demo (Priority: P3)

A demo visitor switches the demo to how printshop looks right after installing, walks through
the setup wizard, and can go back to the filled demo.

**Why this priority**: it shows newcomers what setting up involves, and is a way to look at the
first-run experience and the P1S without a new installation or a P1S.

**Independent Test**: open the demo, trigger the fresh start, finish the wizard for each model,
and return to the filled demo.

**Acceptance Scenarios**:

1. **Given** the filled demo, **When** the visitor triggers the fresh start, **Then** there is no
   printer, spool, project, equipment or history, and the wizard offers itself.
2. **Given** the demo's wizard, **When** the visitor picks a model and continues, **Then** it
   succeeds with made-up details, contacting no printer, and shows that model with a few
   made-up loaded spools, as after a first connection.
3. **Given** a fresh start, **When** the visitor goes back to the filled demo or reloads,
   **Then** the usual demo returns.
4. **Given** a real installation, **When** the owner uses it, **Then** there is no control that
   empties it.
5. **Given** the demo's wizard, **When** the visitor types the made-up values its hint gives for a
   wrong access code, a printer that is off or a mismatched model, **Then** the wizard responds as
   a real installation would.

---

### Edge Cases

- The owner has a printer that is neither a P2S nor a P1S: the wizard says only those two are
  supported.
- The connected printer is evidently not the model that was picked: the wizard says what it
  found and saves the matching model, never the mismatched one. When it can't tell, the owner's
  pick stands.
- The printer is off: the default printer is still shown.
- The computer blocks printshop from the home network: the wizard says how to allow it.
- The owner changes the printer's address or access code: they fix it in the wizard.
- The owner changes the model: spools, projects and print history stay. The old printer and the
  parts on it, such as plate and hotend, are kept and marked as no longer on the printer, and the
  new printer is added. AMS units stay connected. Upkeep done on the old machine does not count
  for the new one.
- The owner switches back to an earlier model: the kept printer is used again, not added twice,
  and the parts that were taken off it go back on. Parts since removed or used up stay off.
- The model is picked for the first time, at first setup or later: that model's stock plate and
  hotend are put on it. An installation that already has parts on that printer gets nothing new.
- The P1S reports only what changed since its last report: nothing already known is lost.
- An original AMS says less than an AMS 2 Pro (humidity, for one): what is missing is left out.
- A project file sliced for a P2S is opened on a P1S installation: it opens and names the
  printer it was sliced for.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: printshop MUST support an installation with one P2S or one P1S.
- **FR-002**: The install and connect steps run on the computer MUST NOT ask for anything about
  the printer or the Bambu account.
- **FR-003**: A setup wizard in the app MUST collect the printer model and connection details,
  try them, and save the printer as the default. The model MUST be savable without a working
  connection. Its help MUST describe that model's screens.
- **FR-004**: Loaded spools, remaining filament, the running print, print history and printer
  hours MUST work on a P1S as they do on a P2S, with an AMS or AMS 2 Pro.
- **FR-005**: Readings a printer does not report MUST be left out.
- **FR-006**: The maintenance list MUST be specific to the printer: jobs, intervals,
  instructions and the spares each job takes, following Bambu's guidance for that model.
- **FR-007**: The printer's name and picture MUST match the chosen model everywhere it is
  shown, connected or not.
- **FR-008**: The starter kit, the accessory list, nozzle and hotend wording and order import
  MUST follow the owner's printer.
- **FR-009**: An existing P2S installation MUST keep working after the update with nothing to do
  and nothing lost. Its saved printer becomes the default printer, as a P2S.
- **FR-010**: printshop MUST only read from a P1S, as from a P2S.
- **FR-011**: The manual, the README and setup requirements MUST say which printers are
  supported and whether each has been tried on real hardware.
- **FR-012**: The wizard MUST offer itself while no printer is set up, MUST be skippable, and
  MUST be available afterwards to
  redo setup. Redoing setup MUST NOT erase spools, projects, equipment or history.
- **FR-013**: Only the owner MUST be able to use the wizard. A saved access code MUST NOT be
  sent back to any browser, logged or shown to guests.
- **FR-014**: The demo MUST offer a fresh start showing the app as newly installed, including
  the wizard, and a way back to the filled demo.
- **FR-015**: The demo's wizard MUST NOT need real connection details or send anything typed
  into it anywhere.
- **FR-024**: The demo's wizard MUST let a visitor reach each failure (wrong access code, printer
  off, mismatched model) by made-up values its hint names; anything else succeeds.
- **FR-016**: A real installation MUST NOT have the fresh start control.
- **FR-017**: Everything that differs between models (name, picture, connection help, readings,
  upkeep, box contents, hotends and fitting hardware) MUST be described per model, so a later
  model is added by describing it, without reworking the wizard or the other models.
- **FR-018**: Nothing MUST take a printer that isn't one model to be the other, or assume that
  what the P2S and P1S share (one nozzle, an enclosure, the same AMS types) holds for all. The one
  exception: what was saved before this feature is taken as the P2S, the only model supported
  then, including an existing installation whose printer can't be identified.
- **FR-019**: Saved data MUST record which model it is about, so that adding a model needs no
  change to what installations have already saved.
- **FR-020**: The wizard MUST offer signing in to the Bambu account as an optional step, also
  available later. No setup step on the computer may ask for it. The sign-in token and emailed
  code MUST be protected as the access code is.
- **FR-021**: Changing the model MUST NOT delete equipment or records. The old printer and the
  parts installed on it MUST be kept as not on the printer, and the new printer added. Each MUST
  record which model it was taken off, so that switching back restores them.
- **FR-022**: When the connected printer is evidently another model than the one picked, the
  wizard MUST say so and MUST NOT save the connection under the picked model.
- **FR-023**: A printer of a model used for the first time MUST get that model's stock plate and
  hotend, which the owner can edit or remove. The rest of what came in the box MUST still be
  addable afterwards, without doubling the plate or hotend.
- **FR-025**: The wizard MUST ask which AMS there is (AMS 2 Pro, AMS or AMS HT) and list it as set
  up, whether or not the printer says which it is.
- **FR-026**: The desk MUST show only the printer and AMS units in use. Others that are owned or on the
  way MUST be on a storage shelf of their own, shown only when there's something on it.

FR-017 to FR-019 apply as far as they make sense: they shape how the P2S and P1S differences are
handled, and do not call for structure that only an unsupported model would use.

### Key Entities

- **Default printer**: the one printer of an installation: its model (P2S or P1S) and, once
  connected, how to reach it. The model decides the name, picture, maintenance list, box contents,
  accessories and connection help.
- **Maintenance record**: what was done and when, belonging to one physical printer.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A P1S owner gets from a fresh install to seeing loaded spools in under 10 minutes,
  using only the wizard's instructions, and
  types no printer detail into a terminal.
- **SC-002**: On a P1S installation, no screen or message calls the printer or its parts a P2S.
- **SC-003**: Every P1S maintenance job agrees with Bambu's published guidance, with none
  telling the owner to lubricate the carbon rods.
- **SC-004**: An existing P2S installation shows the same spools, equipment, maintenance and
  history before and after the update.
- **SC-005**: Adding a later model changes nothing that owners of a P2S or P1S see or have saved.

## Assumptions

- Which parts are on the printer only records where things are, and the printer can't be relied
  on to detect them. Moving parts off and back on at a model change (FR-021) and adding stock
  parts (FR-023) are kept, at the lowest priority: they come last and may follow the
  rest of the feature.
- An AMS is required: printshop follows what's loaded through it. The external spool alone isn't
  supported.
- One printer per installation. Workflows for several wait until there are users who need them,
  and nothing is built for them now.
- "Setup process" means the steps run on the computer.
- As with other changes, anyone at home counts as the owner. Without https at home, the access
  code and Bambu sign-in code typed in the wizard cross the home network unencrypted.
- The other printers Bambu sells are out of scope for now. They are expected later, so this
  feature is made ready for them without building anything that only they would need.
- There is no P1S to test with (confirmed by the owner, 2026-12-26), so P1S behavior is checked
  against made-up and published reports, and documented as not yet tried on hardware until someone confirms it.
- Printing on the P1S uses the same 0.4 mm project files workflow; slicing settings are not
  converted between printers.
- The filled demo stays a P2S. A P1S is seen in it by way of the fresh start.
- The differences from the P2S are larger than convenience features: rods and their upkeep,
  the hotend, readings, screens and appearance. Details come from public sources. Planning
  couldn't read Bambu's documentation, so the owner checks them before they ship.
