# Feature Specification: Shelf Layouts

**Feature Branch**: `020-shelf-layouts`

**Created**: 2027-01-01

**Status**: Draft. To be built once the Rust server's trial is over and it has been released.

**Summary**: The Filament tab arranges its shelves to fill the wall, offers two other arrangements in the sort menu, lets
the spools on the way join whatever is shown, and moves the gram counter away from the search and filters.

## Background

Every material has a shelf of its own, as long as its spools need. Shelves stand in alphabetical order, and one that doesn't
fit beside the last starts a new row. Most materials have one or two spools and a few have five or six, so rows often end
early. The demo's 34 spools need 4 rows on a computer and take 5. On a phone every material starts a new row, so they need
12 rows and take 19.

The gram counter stands beside the search and the filters, and takes width from both although it has nothing to do with
either.

On the way is a filter that clears all the others, so spools that are coming can only be seen without the ones that are here.

## Words used here

- **Spot**: the room one spool takes on a shelf, with its caption. Every spot on the wall is the same width.
- **Row**: the spots side by side across the wall. How many there are depends on the width of the screen.
- **Arrangement**: how the spools are spread over the rows. The sort menu picks it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Shelves that fill the wall (Priority: P1)

The owner opens the Filament tab. Each material still has its own shelf with its name above it, but the shelves are placed in
the order that fills the rows best, so more spools are in view and little of the wall is bare.

**Why this priority**: The bare space is the problem to solve, and this is what everyone sees without choosing anything.

**Independent Test**: Open the tab with the demo's spools and nothing chosen before. The shelves take 4 rows at the full
width of a computer and 12 on a phone.

**Acceptance Scenarios**:

1. **Given** no order was ever chosen, **When** the tab is opened, **Then** the arrangement is Best fit.
2. **Given** a row with room for two more spools, **When** a material further on has two or fewer, **Then** one that fits is
   placed there.
3. **Given** Best fit, **When** the same spools are shown again at the same width, **Then** every shelf is where it was.
4. **Given** a material with more spools than a row has spots, **When** it's shown, **Then** it goes on in the next row, and
   other materials can stand beside its end.
5. **Given** any arrangement, **When** two rows are compared, **Then** their spots line up from top to bottom.

---

### User Story 2 - Materials from A to Z (Priority: P2)

The owner wants to find a material by its name. They choose Sort by material, and the shelves stand in alphabetical order, as
they always did. Some rows end early, which is expected here.

**Why this priority**: Best fit gives up the alphabetical order, so there has to be a way to get it back.

**Independent Test**: Choose Sort by material and read the names from left to right and top to bottom.

**Acceptance Scenarios**:

1. **Given** any arrangement, **When** Sort by material is chosen, **Then** the shelves are in alphabetical order.
2. **Given** that order, **When** the next material doesn't fit in what's left of a row, **Then** it starts the next row and
   the rest stays empty.

---

### User Story 3 - One long shelf by color (Priority: P2)

The owner is looking for a color and doesn't mind the material. They choose Sort by color, and all spools stand on one long
shelf that runs on from row to row, from one end of the color wheel to the other.

**Why this priority**: It has no gaps at all and answers a question that material shelves can't, but it isn't needed for the
first story to work.

**Independent Test**: Choose Sort by color. Every row but the last is full, neighbors have similar colors, and each spool
says what it's made of.

**Acceptance Scenarios**:

1. **Given** any arrangement, **When** Sort by color is chosen, **Then** the spools of all materials stand together in color
   order, with grays, white and black at the end.
2. **Given** the long shelf, **When** a spool is shown, **Then** its caption has its material under its name.
3. **Given** the long shelf, **When** there are more spools than fit in a row, **Then** every row but the last is full, and
   the shelf itself reaches across the whole wall in every row.
4. **Given** the long shelf, **When** Least left first or Longest since dried is chosen, **Then** it stays one long shelf, in
   that order.

---

### User Story 4 - The counter away from the filters (Priority: P2)

On a computer the gram counter stands at the right end of the row with the tabs. The search and the filters have the whole
width below it.

**Why this priority**: It clears the rows that are used to find a spool, and can be done apart from the shelves.

**Independent Test**: Open the tab on a computer. The counter is level with the tabs, its right edge lines up with the
shelves, and nothing else shares the rows of the search and the filters.

**Acceptance Scenarios**:

1. **Given** a screen with room for it, **When** the Filament tab is open, **Then** the counter is as tall as the tabs, level
   with them, and ends where the shelves end.
2. **Given** the counter there, **When** it's pressed, **Then** the usage opens, as it does today.
3. **Given** a phone, **When** the tab is open, **Then** the counter has its own row between the filters and the shelves, as
   today.
4. **Given** the Equipment or Projects tab, **When** it's open, **Then** the counter isn't there.

---

### User Story 5 - What's on the way, beside what's here (Priority: P2)

The owner wants to see what the wall will look like once an order arrives. They press On the way, and those spools join the
ones already shown, drawn as the dashed boxes they are today. Nothing else they picked changes.

**Why this priority**: It's useful in every arrangement and doesn't depend on any of them.

**Independent Test**: With All pressed, press On the way. Both are pressed, and every spool that's here or coming is shown.
Press it again, and only the ones that are here are left.

**Acceptance Scenarios**:

1. **Given** All is pressed, **When** On the way is pressed, **Then** both stay pressed and the spools on the way stand among
   the others, by the rules of the arrangement.
2. **Given** PLA is pressed, **When** On the way is pressed, **Then** the PLA that's here and the PLA on the way are shown.
3. **Given** Sealed is pressed, **When** On the way is pressed, **Then** the sealed spools and those on the way are shown.
4. **Given** On the way is pressed, **When** All or any other filter is pressed, **Then** On the way stays pressed.
5. **Given** On the way is pressed, **When** it's pressed again, **Then** only its spools leave, and the other filters stay as
   they were.
6. **Given** All and On the way are pressed, **When** All is pressed, **Then** it's released, and only the spools on the way are
   shown.
7. **Given** only On the way is pressed, **When** All or any other filter is pressed, **Then** the spools it stands for join
   those on the way. **When** On the way is pressed instead, **Then** All is pressed again, so the wall isn't empty.

### Edge Cases

- **Saved choices**: an order chosen before this feature is kept. Someone who had chosen Sort by color gets the long shelf.
- **A spool is added, finished or filtered out**: in Best fit this can move other shelves. They slide to their new places, as
  spools do today when the order changes, and follow the motion settings.
- **Filters and search**: what's left is arranged by the same rules. With one material there's one shelf.
- **Nothing fits exactly**: Best fit can still leave gaps, mostly in the last row. It doesn't split a shelf to close them.
- **A name longer than its shelf**, such as a translucent or support material with a single spool: it takes a second line.
  No name is cut short, and the boards in that row stay level.
- **Two spools of one color in different materials**: on the long shelf the captions tell them apart.
- **The window gets wider or narrower, or a phone is folded**: the spools are arranged anew for the spots there are.
- **A material that only has spools on the way**: it has a filter button while On the way is pressed. If On the way is turned
  off while that material is picked, the pick goes with it, and everything that's here is shown if nothing else was picked.
- **The last spool on the way arrives while On the way is pressed**: the button goes away, as it does today, and the other
  filters stay.
- **Finished** takes the place of Open and Sealed, and keeps the picked material.
- **Needs**: spools with too little are dimmed where they stand, in every arrangement.
- **Very many spools**: they change places at once instead of sliding, as today.

## Requirements *(mandatory)*

### Functional Requirements

**The sort menu**

- **FR-001**: The sort menu MUST offer, in this order: Best fit, Sort by material, Sort by color, Least left first and
  Longest since dried.
- **FR-002**: Best fit MUST be used until another one is chosen.
- **FR-003**: The choice MUST be remembered on that device, as it is today, and a choice made earlier MUST be kept.

**Shelves of one material: Best fit and Sort by material**

- **FR-004**: Every material MUST have its own shelf with its name, number of spools and weight above it, as today.
- **FR-005**: A shelf MUST NOT be split over rows unless its material has more spools than a row has spots.
- **FR-006**: Best fit MUST choose which shelves share a row so that as few spots as it can are left empty before the last
  row, and MUST NOT take more rows than Sort by material would.
- **FR-007**: Best fit MUST give the same result for the same spools and width, and keep to alphabetical order where that
  costs no room.
- **FR-008**: Sort by material MUST keep the shelves in alphabetical order, even where that leaves gaps.
- **FR-009**: Within a shelf, both MUST order the spools by color.
- **FR-010**: Neighboring shelves MUST have a visible gap between them that takes no spot.

**One long shelf: the other three**

- **FR-011**: Sort by color, Least left first and Longest since dried MUST put the spools of all materials on one shelf in
  that order, filling each row before the next.
- **FR-012**: There, each spool's caption MUST say its material, with the brand if it isn't Bambu Lab, and there MUST NOT be
  names above the shelf.
- **FR-013**: The long shelf MUST reach from one edge of the wall to the other in every row, including one that isn't full.

**On the way**

- **FR-014**: On the way MUST turn on and off by itself. Pressing it MUST NOT change any other filter, and pressing another
  filter or All MUST NOT change it.
- **FR-015**: While it's on, spools on the way MUST be added to what the other filters show. A picked material and the search
  MUST apply to them too; Running low, Sealed and Finished MUST NOT leave them out.
- **FR-016**: While it's off, spools on the way MUST NOT be shown. It MUST be off when the page is opened.
- **FR-017**: All MUST show as pressed whenever no filter but On the way is, unless it was switched off. It can be switched
  off only while On the way is pressed, and then only the spools on the way are shown.
- **FR-018**: The number on On the way MUST be how many spools it adds or would add with the materials picked.
- **FR-019**: Spools on the way MUST stay recognizable among the others without opening them, by their dashed box and the
  words On the way. Mark all arrived MUST be offered while they're shown, as today.

**How the filters work together**

- **FR-027**: There MUST be an Open filter beside Sealed, for opened spools that aren't finished.
- **FR-028**: Open, Sealed and Finished MUST take each other's place. Materials add up, and Running low narrows.
- **FR-029**: A press MUST show something. Earlier picks that would leave it with nothing are released, and no others: the
  material is kept longest. Releasing a button MUST NOT leave an empty wall either.
- **FR-030**: The number on a button MUST be how many spools it shows, or would show once it's pressed.
- **FR-031**: With every material picked, All MUST show instead, since nothing is left out.

**The wall**

- **FR-020**: All spots MUST be the same width and line up between rows, and full rows MUST end where the search and the
  counter end.
- **FR-021**: Everything a spool shows and does today MUST stay: its drawing, weight, low warning, place, moods, and opening
  its card when it's pressed.
- **FR-022**: No letter of a name may be lost on a box's label, for any material in Bambu's list, in any arrangement.
- **FR-023**: All arrangements MUST work at every width the page supports, on folding phones, with the lamp on and off, and
  for guests.

**The counter**

- **FR-024**: Where the tabs leave room, the counter MUST stand at the right end of their row, as tall as they are. It MUST
  NOT share a row with the search or the filters at any width.
- **FR-025**: Where they don't, it MUST have a row of its own under the filters.
- **FR-026**: The counter MUST show the same numbers, open the usage, and be hidden from the same guests as today.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the demo's 34 spools on hand, Best fit takes 4 rows instead of 5 on a wall with 9 spots a row, and 12
  instead of 19 on a phone with 3.
- **SC-002**: With those spools on a phone, the shelves take at least 30% less height than today in every arrangement.
- **SC-003**: With any of the three long-shelf orders, no row but the last has an empty spot, at any width and with any
  number of spools.
- **SC-004**: Best fit never takes more rows than Sort by material, for any set of spools and any width.
- **SC-005**: Measured at a phone's, a tablet's and a computer's width, spots in different rows are at most 1 pixel out of
  line, no name overlaps another, and nothing makes the page scroll sideways.
- **SC-006**: Seeing what's here and what's on the way together takes one press from the page as it opens.
- **SC-007**: Changing the arrangement takes one choice in a menu that's already there.

## Assumptions

- Nothing is built until the Rust server has been released. Until then only fixes and documents go to `dev`.
- "By color" means all materials together in one range of colors, not material groups sorted by color inside.
- Least left first and Longest since dried now sort inside each material. They move to the long shelf, where the spool to use
  up or dry first is the first one on the wall.
- The number and weight above a shelf count the spools shown on it, so also those on the way while they're shown.
- Only what's on the way is seen by pressing On the way and then All, which switches All off.
- The counter goes by the tabs and not on the shelf itself, so that it's always in the same place.
- The look comes from the working mockup these arrangements were chosen from. Its parts are in [mockups](mockups/); they show
  the layout and aren't finished code. Before and after pictures are approved before it lands.
- Nothing is saved with the spools, so no data changes and the server isn't involved.

### Out of scope

- Arranging shelves by hand.
- Strips with the material's name on the shelf edge, and a rack that keeps sealed boxes apart. Both were drawn and not chosen.
- The shelf of gear in storage on the Equipment tab.
