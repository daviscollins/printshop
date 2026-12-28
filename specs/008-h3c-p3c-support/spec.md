# Feature Specification: Bambu Lab H3C and P3C Support

**Feature Branch**: `008-h3c-p3c-support`

**Created**: 2026-12-27

**Status**: Done, untried on a real H3C or P3C

**Input**: User description: "Just found out there's a user that installed printshop expecting to use it with their H3C and P3C. That's now our next priority. Should be kind of complex though since these are tool changers and have upwards of 7 tools I believe. I don't plan on finishing this tonight but lets get the spec started for those printers"

**Added while drafting**: "These have built in AMS systems so they won't require and external one"

**Added 2026-12-28**: a minimal desk, the default for these two printers and there for everyone.

## Clarifications

### Session 2026-12-27

- Q: Should this include showing two printers in one installation, as the person who asked has both? → A: No. One printer to an installation for now; several at once gets its own spec.
- Q: How is filament that goes past the AMS, such as 2.85 mm TPU, treated? → A: The tool shows it, but it isn't counted off any spool.
- Q: How are the tools kept on the Equipment tab? → A: Each is its own item, with its own number, size, notes and, where the printer reports them, hours.

### Session 2026-12-28

- Q: Can the realistic desk be made to suit an AMS this large? → A: It stays as built, but it isn't what
  these owners start with. They get a minimal desk, and any owner can switch to either.
- Q: Which minimal design? → A: One dark card on the light wall: the print on the left, the spools listed
  on the right, each with a block of its color filled to how much is left. The slot that's printing is
  raised and lighter. No line joins it to the progress bar.
- Q: How do these owners learn there's another desk? → A: A card, once: "Where'd the whimsy go?"

## The two printers

What sets them apart from the printers already supported. Sources are in
[printer-notes.md](printer-notes.md).

| | H3C | P3C |
| --- | --- | --- |
| Toolheads (Bambu's "PrintTools") | 9 | 5 in the box, up to 7 |
| Its own AMS | AMS 3H, 9 slots | AMS 3P, 7 slots |
| Which slot feeds which tool | Slot N feeds tool N | Slot N feeds tool N |
| External AMS units | Optional, up to 4, all through tool 1 | The same |
| Print area, mm | 330 × 320 | 256 × 256 |

One tool prints at a time. The others wait in a rack, each keeping its own nozzle and filament.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect an H3C or P3C and track it (Priority: P1)

An owner picks their printer in the setup wizard and connects it. They aren't asked for an AMS,
since it has its own. They then see every loaded spool and the running print, and filament used
comes off the right spools.

**Why this priority**: an owner has installed printshop for these printers and gets nothing
useful from it today.

**Independent Test**: with made-up reports of each printer, set up, check all 9 or 7 slots and the
print's progress, and check that filament used comes off the right spools.

**Acceptance Scenarios**:

1. **Given** the wizard, **When** the owner picks H3C or P3C, **Then** it is tagged "Beta", its
   own AMS is taken as given, and no other AMS is required.
2. **Given** a connected H3C, **When** the owner opens the Filament tab, **Then** all 9 slots of
   the AMS 3H are there, numbered 1 to 9. On a P3C, the 7 of the AMS 3P.
3. **Given** a print that uses four tools, **When** it runs, **Then** the slot being printed from
   is the one marked, and each of the four spools loses what it gave.
4. **Given** an H3C's or P3C's serial number with another printer picked, **When** the owner
   connects, **Then** the wizard says which printer it found and saves that.
5. **Given** an installation where an H3C or P3C was already connected as another model, **When**
   it is updated, **Then** the owner is told which printer it is and can switch with nothing lost.

---

### User Story 2 - See the tools (Priority: P2)

The owner sees what each tool has: its number, nozzle size and material, the filament in it, and
whether it is printing or in the rack.

**Why this priority**: spools are tracked without it, but the rack of tools is what these printers
are, and sizes can differ from tool to tool.

**Independent Test**: with reports of tools of different sizes, one position empty and one tool
printing, read the printer panel and the Equipment tab.

**Acceptance Scenarios**:

1. **Given** tools of different sizes, **When** the owner opens Equipment, **Then** each tool's
   own size and material are shown under its number.
2. **Given** a P3C with five tools, **When** its tools are shown, **Then** positions 6 and 7 are
   shown as empty, not as tools and not as a fault.
3. **Given** a print changing tools, **When** the owner reads the printer panel, **Then** it names
   the tool that is printing and gives that tool's temperature, never a parked one's.
4. **Given** nine tools, **When** they are shown on a phone, **Then** all can be read without
   scrolling sideways, and they line up.
5. **Given** a tool fed with 2.85 mm TPU past the AMS, **When** it prints, **Then** the tool shows
   the TPU and no spool's weight changes.

---

### User Story 3 - External AMS units alongside the built-in one (Priority: P3)

An owner who also has an AMS, AMS 2 Pro or AMS HT sees it beside the printer's own.

**Why this priority**: it is optional on both printers.

**Independent Test**: with reports of a built-in AMS and two external units, check that every slot
shows, and that a print from an external one takes filament off its spools.

**Acceptance Scenarios**:

1. **Given** an external AMS is connected, **When** the printer reports it, **Then** it appears
   with its slots, shown as feeding tool 1.
2. **Given** a print from an external slot, **When** it runs, **Then** that slot is marked as
   printing, not slot 1 of the built-in AMS.
3. **Given** only external units are in use, **When** the owner looks at the slots, **Then** the
   built-in AMS shows as empty and nothing is reported as wrong.

---

### User Story 4 - Equipment and upkeep that fit (Priority: P4)

The starter kit, "Add accessory", order import and maintenance list are those of the H3C or P3C.

**Why this priority**: tracking works without it.

**Independent Test**: with each printer, add what came in the box, import an order with parts for
it, open maintenance, then switch to a P2S and back.

**Acceptance Scenarios**:

1. **Given** either printer, **When** the owner adds what came with it, **Then** the list matches
   its box, with nine tools on an H3C and five on a P3C.
2. **Given** a P3C, **When** the owner adds a sixth tool, **Then** it can be put on the printer
   and no other comes off.
3. **Given** either printer, **When** the owner opens maintenance, **Then** every job is one for
   that printer, its tools, rack and built-in AMS included, or is marked as printshop's suggestion.
4. **Given** an H3C, **When** plates are offered or imported, **Then** 256 mm plates aren't
   counted as fitting it.
5. **Given** either printer, **When** it reports that an axis or belt needs care, **Then** that job
   comes due. Until then it isn't given a date.
6. **Given** a P3C without the optional dryer, **When** maintenance is shown, **Then** no job is
   about a dryer the printer doesn't report.

---

### User Story 5 - See both in the demo (Priority: P5)

A demo visitor picks H3C or P3C in a fresh start and sees what an owner would.

**Why this priority**: it is where the support is tried, as there is no H3C or P3C here.

**Independent Test**: in the demo, finish the wizard as each printer, and go back.

**Acceptance Scenarios**:

1. **Given** the demo's wizard, **When** the visitor picks either printer, **Then** the desk and
   Equipment tab show its own AMS and tools, and the filled demo is unchanged on returning.

---

### User Story 6 - A minimal desk (Priority: P2)

The top of the page can be one plain card in place of the realistic desk, with the same information.
H3C and P3C owners start with it. Everything below it stays as it is.

**Why this priority**: nine slots and a rack of tools crowd the realistic desk, which is the first
thing these owners see.

**Independent Test**: on each printer, read the print and every slot on both desks, and switch between them.

**Acceptance Scenarios**:

1. **Given** an H3C or P3C and a device where no desk was ever chosen, **When** the page opens, **Then**
   it has the minimal desk. With any other printer, the standard one.
2. **Given** that owner's first look at the desk, **When** it opens, **Then** a card asks "Where'd the whimsy
   go?", says why, and offers both desks. It isn't shown again on that device.
3. **Given** any printer, **When** the owner turns "Minimal desk" on or off in Settings, **Then** the desk
   changes at once, on that device only.
4. **Given** the minimal desk, **When** a print runs, **Then** its picture, name, progress, time left and
   tool are there, with every slot's number, color, name, material, grams and nozzle size, and which
   one is printing.
5. **Given** the minimal desk, **When** nothing is printing, the printer isn't connected or an AMS is
   drying, **Then** it says so, as the standard desk does.

---

### Edge Cases

- The minimal desk has no lamp, so a button switches between light and dark. It has no loose tools or
  cats, so their settings are left out while it's on.
- Guests get the minimal desk where it's the default, without the card.

- A slot whose spool was taken out may still be reported as loaded (seen on a P3C). printshop
  shows what the printer reports, and the owner can correct the slot by hand.
- A slot with a spool that has no Bambu tag can be given one by hand, as on other printers.
- The H3C's AMS reports humidity for two zones: slots 6 and 8, which can dry, and the rest. Each
  zone's reading is shown as that zone's. A part that isn't reported is left out.
- A tool fed past the AMS, as 2.85 mm TPU always is, has an AMS slot that reports as empty. The
  slot is shown empty and the tool shows the filament. While it prints, no AMS slot is marked.
- A tool change in progress, with no tool on the head, shows no tool as printing.
- A tool that is swapped, added or taken out shows as the printer next reports it. One taken out
  keeps its notes, off the printer. If the printer tells the tools apart, it keeps its hours too, and
  one moved to another position takes both along.
- A report that doesn't describe a tool leaves it out. Nothing is guessed.
- Switching to or from another printer: external AMS units go to storage when
  one of these printers is put in use, and come out when it reports them. They stay in use between
  the others where they fit. The built-in AMS goes and comes back with its printer, and spools keep their weights.
- An H3C's or P3C's tools are never counted as a P2S's or X2D's hotends.
- A spare hotend for these printers is sold apart from the tool it goes in, and fits both. It is kept
  as a hotend, not as a tool. A tool fits only the printer it is sold for.
- A drawing or cutting tool in the rack has no nozzle or filament. It is shown as what it is if the
  printer says so, and never as a broken or empty print tool.

## Requirements *(mandatory)*

### Functional Requirements

**Connecting**

- **FR-001**: printshop MUST support an installation with one H3C or one P3C, and tag both "Beta".
- **FR-002**: The wizard MUST tell each from the other printers by its serial number, and describe
  where its connection details are.
- **FR-003**: An H3C or P3C MUST NOT be saved or kept as another model. An installation where that
  has already happened MUST be offered the right one.
- **FR-004**: Setup MUST NOT ask for or require an AMS on these printers.

**Slots and filament**

- **FR-005**: The AMS 3H's 9 slots and the AMS 3P's 7 MUST all be shown, in order and numbered as
  on the printer, wherever other AMS slots are.
- **FR-006**: Spools, the running print, filament used, print history and printer hours MUST work
  as on a P2S, for prints that use any number of tools.
- **FR-007**: External AMS 2 Pro, AMS and AMS HT units MUST be shown when the printer reports
  them, up to four, as feeding tool 1.
- **FR-008**: A slot of an external AMS MUST never be mistaken for one of the built-in AMS.
- **FR-009**: Humidity, temperature and drying MUST be shown for the part of the AMS they are
  reported for.
- **FR-010**: Filament that reaches a tool without going through an AMS, 2.85 mm TPU included,
  MUST be shown on that tool as fed from outside, and MUST NOT change any spool's weight.

**Tools**

- **FR-011**: Each tool's number, nozzle size, nozzle material and filament MUST be shown as that
  tool's, with empty positions shown as empty.
- **FR-012**: The printer panel MUST show which tool is printing and that tool's temperature.
- **FR-013**: On the Equipment tab each tool MUST be its own item, with its position's number, its
  nozzle's size and material, and its notes. Its hours MUST be shown where the printer reports
  them, and left out where it doesn't. Other printers' hotends stay counted as they are now.
- **FR-014**: An H3C MUST hold up to nine tools and a P3C up to seven, in any mix of nozzle sizes.

**The minimal desk**

- **FR-020**: Every device MUST be able to use either desk with any printer, and keep its choice.
- **FR-021**: The minimal desk MUST be what an H3C or P3C starts with until a desk is chosen, and MUST NOT
  be for other printers.
- **FR-022**: Whatever can be read or opened from the standard desk's printer area MUST be on the minimal
  one too, on a phone as well.
- **FR-023**: An H3C or P3C owner MUST be told once, on each device, why the desk is minimal and how to
  change it.

**Equipment, looks and the rest**

- **FR-015**: The starter kit, "Add accessory", order import and maintenance list MUST follow what
  fits each printer, with printshop's own suggestions saying so. Jobs that Bambu ties to the
  printer's own checks MUST come due when it reports them, and the air filter after 1440 hours of
  printing.
- **FR-016**: The names and drawings of the printers and their built-in AMS MUST be as simple as
  the others, true to the real shape, with no logo or lettering.
- **FR-017**: Existing installations with other printers MUST keep working with nothing to do and
  nothing lost, and look the same.
- **FR-018**: printshop MUST only read from these printers. It MUST NOT start drying, change tools
  or load filament.
- **FR-019**: The README, manual and demo MUST name both as supported, in beta.

### Key Entities

- **Printer model**: now also H3C and P3C, which have a rack of tools and an AMS of their own.
- **Tool**: a numbered position on the printer, empty or holding a toolhead with its own nozzle
  size, material, filament and temperature. It is printing or in the rack.
- **Built-in AMS**: the AMS 3H or AMS 3P. It belongs to its printer, and each slot feeds the tool
  of the same number.
- **External AMS unit**: an AMS, AMS 2 Pro or AMS HT, feeding tool 1 on these printers.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An H3C or P3C owner gets from a fresh install to seeing every loaded spool in under
  10 minutes, using only the wizard's instructions.
- **SC-002**: After a print that uses every tool, each spool's weight has gone down by what the
  printer or Bambu reports for it, and no other spool's has changed.
- **SC-003**: Through a print with at least 20 tool changes, the panel never gives a parked tool's
  temperature as the printing one's.
- **SC-004**: No screen calls either printer another model, offers a part that doesn't fit, or
  shows a job for something it lacks.
- **SC-005**: Every maintenance job agrees with Bambu's guidance or is marked as printshop's
  suggestion.
- **SC-006**: Other printers' installations show the same spools, equipment, upkeep and history
  before and after.
- **SC-007**: The owner who asked for this confirms on their real printers that slots, the
  printing tool and filament used are right, before either loses its "Beta" tag.

## Assumptions

- There is no H3C or P3C here to test with. How they report is known from other projects' code and
  captures, not from one seen here. The owner who asked may be able to try it and send a report
  with private details removed. That hasn't been asked.
- Both printers always come with their own AMS. No listing sells one without it.
- With an external AMS on tool 1, slot 1 of the built-in AMS isn't used. This is worked out from
  Bambu's color limits (24 = 8 + 16, 22 = 6 + 16), not stated by Bambu.
- The AMS lite isn't named as working with either printer, so it isn't offered.
- They connect over the home network as the P2S does. Which settings that needs, such as LAN Only,
  is unconfirmed for both.
- Serial numbers start with 32X for the H3C and 331 for the P3C, as Bambu Studio's own files say.
- The P3C is taken to use the same 256 mm plates as the P2S: the size matches and the store lists the
  same kinds. Bambu Studio treats it as that size too.
- The H3C's plates are a larger size: 330 × 320 mm in Bambu Studio, the same as the H2C's.
- Bambu's documentation refuses automated reading. The owner has given the maintenance pages of
  both printers, what's in each box and what is sold for each, noted in
  [printer-notes.md](printer-notes.md).
- Bambu gives a number for the air filter and little else, so most other intervals will be printshop's own.
- The drawings follow the owner's pictures of both, which aren't put in the repository. Each is
  drawn with its own AMS standing on it, as one tall tower: the H3C light silver, the P3C a darker
  grey, with the screen at the top left and the row of tools behind the glass.
- The optional dryer for the P3C's AMS is shown only through what the printer reports.
- An owner with both printers uses one, or runs printshop twice. Showing several printers at once
  is out of scope and gets its own spec.
- Tracking the weight of spools that feed past an AMS is out of scope, as for the X2D.
- Tracking drawing and cutting jobs, blades and markers is out of scope.
- The H2 series, the H2C's different hotend changer included, and the A2L are out of scope.
- The filled demo stays a P2S.
