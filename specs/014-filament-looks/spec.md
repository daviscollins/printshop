# Feature Specification: Filament Colors and Glitter on the Spool Card

**Feature Branch**: `014-filament-looks`

**Created**: 2026-12-29

**Status**: Draft

**Input**: User description: "One thing that's always bothered me is the fact that the color picker is shown for spools
things like Dawn Radience even though it has an extreme gradient. I suppose we should allow the user to config those
manually. So that gradient would have like several colors selected I suppose like orange, teal, purple, maroon or
whatever the actual gradient of that filament is. Also things like galaxy PLA which have a base filament color and then
a glitter color. Nebulae is purple base with green/teal glitter shift or something like that. The way the spools are
displayed now is actually pretty great and spot on, but there's just a bit of a disjoint between what is displayed and
the config menu when you open a spool"

## Background

A spool that has several colors is already drawn with all of them. The spool card is what disagrees: it has one color
picker, which shows only the first color, and picking in it replaces all of them with one. Glitter is drawn white for
any material whose name says Galaxy or Sparkle, and there's nowhere to say what color it really is.

Not every multi-color filament is a gradient. Some Silk ones are color shifts, with their colors side by side, and
printshop draws those as gradients too.

Marble has specks of a second color, which printshop draws as flat matte. Metal has a fine shimmer, which printshop
leaves out, drawing it like Silk.

A filament's **look** is its colors, how they're arranged, its glitter or speck colors, and its finish. The arrangement
is **gradient** (one color blends into the next) or **side by side** (a hard split, like the half and half circle in
Bambu's store).

## Clarifications

### Session 2026-12-29

- Q: Should project cards use hand-set colors to find matching filament? → A: Yes, the first of them.
- Q: What does a Galaxy or Sparkle spool show once every glitter color is removed? → A: White glitter.
- Q: What should Reset restore for a Bambu filament? → A: The colors in Bambu's official list.
- Q: How are color-shift Silk filaments, such as Blue Hawaii, drawn? → A: Half and half, not as a gradient.
- Q: What is the side by side choice called on the card? → A: Color shift. "Side by side" below describes how it's drawn.
- Q: How much of a look can be changed? → A: Bambu filaments relatively strictly, only what the product has (no marble
  on a Galaxy). Other brands very configurably, with every finish option.
- Q: Does PLA Metal get glitter? → A: It's a finish of its own, drawn as finer glitter.
- Q: How are brand, material and color entered? → A: As select boxes wherever the values come from a known list, with
  Other on the brand for typing one in. The card should be slick and intuitive.
- Q: How does a project card draw a filament that has a matching spool? → A: With that spool's look. With no match, in the
  file's color.
- Q: What do the swatches in the card's color list show for a filament with a look set by hand? → A: That look, not
  Bambu's official colors.
- Q: Where is a color shift drawn split? → A: Only in swatches, bars and on sealed boxes. A spool or roll is the first
  color, and the others come out where the light falls, turning with it on a spool seen face on.
- Q: How does a gradient stay distinct from that on a spool seen face on? → A: Its colors run straight down, as in a
  print, with less white shine over them.

## What can be changed

| | Bambu's listed filaments | Other brands |
|---|---|---|
| Color shades | Yes | Yes |
| Number of colors | As Bambu lists it | One to eight |
| Gradient or side by side | As Bambu makes it | Either |
| Glitter colors | Galaxy and Sparkle only | Yes |
| Speck colors | Marble only | Yes |
| Metallic shimmer color | Metal only | Yes |
| Shine, see-through, fiber flecks | As the material is | Yes |

The stories below that add or remove colors, switch the arrangement or put glitter on a filament that has none are
about other brands.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The card shows and edits every color (Priority: P1)

The owner opens a Dawn Radiance spool. The card shows its four colors, in the order they're drawn. The owner can change
any one of them or reorder them, and the spool drawing at the top of the card follows. Bambu's filament can't gain or
lose a color; another brand's can.

**Why this priority**: This is the complaint itself, and today one touch of the picker throws the other colors away.

**Independent Test**: Open a multi-color spool, change one color, save, and reopen it. The other colors are unchanged
and the desk draws what the card shows.

**Acceptance Scenarios**:

1. **Given** a spool with four colors, **When** its card is opened, **Then** four colors are shown, matching the
   drawing.
2. **Given** that card, **When** the second color is changed, **Then** only the second color changes, in the preview
   and, after saving, on the desk.
3. **Given** a spool with one color, **When** a second color is added and saved, **Then** it's drawn as a gradient
   unless side by side is chosen.
4. **Given** a spool with several colors, **When** all but one are removed, **Then** it's drawn in that one color. The
   last color can't be removed.
5. **Given** a Blue Hawaii spool that was never edited, **When** it's shown, **Then** its two colors are split half and
   half, with no blend between them.
6. **Given** a spool with two or more colors, **When** its arrangement is switched and saved, **Then** it's drawn that
   way everywhere.

---

### User Story 2 - Glitter has its own color (Priority: P2)

A Galaxy Nebulae spool has a purple base with green and teal glitter. The card shows the base color and, apart from it,
the glitter colors. A Marble spool shows its speck colors the same way, and only a Marble one does. Bambu's Galaxy and
Sparkle filaments come with their glitter colors filled in, and the owner can change them.

**Why this priority**: It's the other half of the request. The spools are recognizable without it, but not true to the
filament.

**Independent Test**: With a Nebulae spool nobody has edited, the desk shows colored glitter on purple. Change the
glitter colors on its card and the drawing follows.

**Acceptance Scenarios**:

1. **Given** a Bambu Galaxy or Sparkle spool that was never edited, **When** the desk is shown, **Then** its glitter is
   drawn in the colors printshop ships for that filament.
2. **Given** its card, **When** the glitter colors are changed and saved, **Then** the spool is drawn with the new ones
   everywhere.
3. **Given** a Bambu Galaxy spool, **When** its card is opened, **Then** glitter colors can be changed and nothing
   offers specks, a second base color, another arrangement or another finish.
4. **Given** a spool of another brand with no glitter, **When** a glitter color is added and saved, **Then** it's drawn
   with glitter, whatever its material is called.
5. **Given** a Galaxy spool of another brand with no glitter color set, **When** it's shown, **Then** its glitter is
   white, as today.
6. **Given** a Bambu Galaxy spool, **When** every glitter color is removed and saved, **Then** its glitter is white, and
   the shipped colors come back only on reset.
7. **Given** a Bambu Marble spool that was never edited, **When** it's shown, **Then** it has matte specks in the colors
   printshop ships for it.

---

### User Story 3 - Set it once for a filament (Priority: P2)

The owner has two Nebulae spools and orders a third. Fixing the look on one fixes the others, and the new one arrives
looking right.

**Why this priority**: Chosen by the owner. Without it the work is repeated for every roll.

**Independent Test**: With two spools of one filament, change the colors on one and save. Both change. Add a third of
the same filament; it has the same look.

**Acceptance Scenarios**:

1. **Given** several spools of one filament, **When** one is given a new look, **Then** all of them have it, and the
   card said beforehand that they would.
2. **Given** a filament with a look set by hand, **When** a spool of it is added by hand, from an order, by the printer
   or from Bambu's library, **Then** it has that look.
3. **Given** a look set by hand, **When** the owner resets it, **Then** every spool of that filament goes back to
   Bambu's official colors if it's on that list, or else to the colors the printer, Bambu or the order gave, and to the
   shipped glitter.
4. **Given** a look set by hand, **When** printshop syncs with the printer or Bambu, **Then** the look stays.

---

### User Story 4 - Say it while adding a spool (Priority: P3)

While adding a spool of another brand, the owner describes a two-color or glitter filament there and then.

**Why this priority**: It can be done on the card right after adding, so this only saves a step.

**Independent Test**: Add another brand's filament with three colors and a glitter color, and find it drawn that way.

**Acceptance Scenarios**:

1. **Given** the step that describes another brand's filament, **When** several colors and glitter are chosen, **Then**
   the preview and the added spool show them.
2. **Given** a filament that already has a look, **When** it's being added again, **Then** that look is already filled
   in.

---

### User Story 5 - Pick from lists, don't type (Priority: P2)

On a Bambu spool's card, brand, material and color are chosen from lists, so a value can't be mistyped into something
Bambu doesn't sell. Another brand is chosen from the list too, or typed in under Other.

**Why this priority**: Strict rules for Bambu filaments only hold if its brand, material and color can't be mistyped.

**Independent Test**: Change a Bambu spool to another material and color, and add a brand that isn't on the list, without
typing anything but that brand's name.

**Acceptance Scenarios**:

1. **Given** a Bambu spool's card, **When** brand, material or color is opened, **Then** it's a list of choices, with the
   present value selected.
2. **Given** that card, **When** another material is chosen, **Then** the colors offered are that material's, and the
   drawing follows the chosen one.
3. **Given** the brand list, **When** Other is chosen, **Then** a field appears for typing the brand.
4. **Given** a spool whose brand, material or color isn't on a list, **When** its card is opened, **Then** its value is
   shown as it is, and saving without touching it keeps it.

### Edge Cases

- **The same filament** means the same brand, material and color name. Spools without a color name count as the same
  when the colors they were given by the printer, Bambu or the order also match. Capitals and stray spaces don't matter.
- **Renaming**: a spool whose brand, material or color name is changed takes the look of the filament it now is. The
  others keep theirs.
- **Spools that already differ**: existing spools of one filament keep their own colors until a look is saved for it.
- **Saving a card without touching the look** changes no other spool.
- **Picking another Bambu color** on the card shows that filament's look, not the colors typed before.
- **Deleting every spool of a filament** doesn't forget its look; the next one has it.
- **Clear filament** stays see-through when its colors are changed.
- **Very small drawings and swatches** must stay recognizable with up to eight colors and glitter.
- **A spool with no known color** can be given one, or several.
- **Changing a spool's brand or material** drops the options the new one doesn't allow.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The spool card MUST show every color of the spool, in drawing order, in place of the single picker.
- **FR-002**: The owner MUST be able to change and reorder a filament's colors. For another brand the owner MUST also be
  able to add and remove them, from one to eight.
- **FR-003**: The card MUST show glitter colors separately from filament colors, and the owner MUST be able to change,
  add and remove them, from none to four, where the filament may have glitter (FR-021, FR-022).
- **FR-004**: The drawing on the card MUST follow every change before it's saved, and MUST match what the desk draws
  after.
- **FR-005**: Every place that draws a spool or its color MUST use the filament's look. A project card draws a filament
  with the look of the matching spool, and in the file's color when there's none.
- **FR-006**: Saving a changed look MUST apply it to every spool of that filament, and the card MUST say how many others
  that is before saving.
- **FR-007**: New spools of that filament MUST take the look, however they're added.
- **FR-008**: A look set by hand MUST survive syncing with the printer and Bambu, restarts and updates.
- **FR-009**: The owner MUST be able to reset a filament's look: to the colors in Bambu's official list when it's on it,
  otherwise to those the printer or order gave, and to the shipped glitter. This MUST also be offered when a Bambu
  spool's colors differ from the list without a look set, as after picking one color with today's picker.
- **FR-010**: Setting a look MUST NOT change how a spool is recognized: matching it to a printer slot, Bambu's library
  or an order keeps using the colors those give.
- **FR-017**: Project cards MUST find matching filament by the look's first color, so correcting a wrong color by hand
  also corrects what a project says is on the shelf.
- **FR-024**: Metallic MUST be a finish of its own: a shimmer of finer, denser flecks than Galaxy and Sparkle glitter,
  clearly different from it on the spool. Bambu's PLA Metal MUST have it without any setup, and another brand's filament
  can be given it. Its shimmer color can be changed, and is white until then.
- **FR-025**: Brand MUST be a select box: Bambu Lab, the brands already on the shelf, other well-known filament brands,
  and Other, which lets the owner type one.
- **FR-026**: For a Bambu spool, material and color MUST be chosen from Bambu's list, or Not listed (FR-030). The color MUST be picked in one
  place that shows both its swatch and its name, not in separate swatch, name and color controls. Its swatches show each filament's
  look, including one set by hand.
- **FR-027**: For another brand, material MUST be a select box of common materials, with Other for typing one, and the
  color name stays free text.
- **FR-028**: Values no list has, such as a material or color Bambu has stopped listing, MUST be kept and shown. Adding a
  spool MUST choose brand and material the same way as the card.
- **FR-031**: Glow in the dark MUST be a finish. The spool itself MUST glow in its own color, subtly, and clearly more
  with the lamp off. Bambu's PLA Glow MUST have it without any setup; another brand's filament can be given it; other
  Bambu materials can't.
- **FR-032**: With the lamp off, the glints on spools MUST dull clearly, and filament colors stay as they are, so the
  spools still work as swatches and glow in the dark stands out.
- **FR-011**: printshop MUST ship glitter colors for Bambu's Galaxy and Sparkle filaments, and MUST draw them on those
  that haven't been edited.
- **FR-012**: A spool with glitter colors MUST be drawn with glitter in those colors. A Galaxy or Sparkle one without
  any, whether none was ever set or the owner removed them all, MUST be drawn with today's white glitter.
- **FR-013**: The drawing of single-color spools without glitter MUST look as it does today, except for Marble and Metal.
- **FR-018**: A multi-color filament MUST be drawn as its arrangement says, in every drawing and swatch: blended for a
  gradient, or split into equal hard-edged parts, in order, for side by side. The exception is
  a spool or roll, which is drawn as real filament looks wound: a side by side one is its first color, with the others
  coming out where the light falls.
- **FR-019**: For another brand, the card MUST let the owner choose the arrangement of a filament with two or more
  colors, in the card and in the describe step. It's part of the look: it applies to every spool of the filament, and
  reset restores it.
- **FR-020**: printshop MUST know which of Bambu's multi-color filaments are side by side, without any setup. Others
  default to gradient.
- **FR-021**: For a Bambu filament the card MUST offer only what the product has: shades of its listed colors, glitter
  colors for Galaxy and Sparkle, and speck colors for Marble. Its number of colors, arrangement and finish are fixed.
- **FR-030**: Bambu's material and color lists MUST end with "Not listed", for filament Bambu released after this
  printshop. A color that isn't listed is named by hand and follows its material's rules, with its number of colors and
  arrangement free. A material that isn't listed is named by hand and gets every option (FR-022).
- **FR-029**: Every brand but Bambu Lab, whether picked from the list or typed under Other, MUST get the same open,
  less strict card (FR-022, FR-027).
- **FR-022**: For another brand the card MUST offer every option whatever the material is called: colors, arrangement,
  glitter, specks, shine (silk, regular, matte), metallic shimmer, see-through and fiber flecks. Each starts from what
  the material's name suggests.
- **FR-023**: printshop MUST ship speck colors for Bambu's two Marble filaments. Specks are drawn dull, apart from
  glitter, and take up to four colors.
- **FR-014**: The describe step of adding another brand's filament MUST offer the same options.
- **FR-015**: Only the owner may change a look. Guests only see it.
- **FR-016**: The demo MUST show at least one multi-color and one glitter filament, with made-up spools.

### Key Entities

- **Filament**: a brand, material and color name, shared by any number of spools.
- **Look**: one to eight colors in order, their arrangement, up to four glitter colors, up to four speck
  colors, a shimmer color and a finish. It comes from the printer, Bambu or the catalog,
  and the shipped glitter, unless the owner set one by hand for the filament.
- **Spool**: one roll. It keeps the colors it was given and is drawn with its filament's look.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every spool, the colors on its card are the colors in its drawing.
- **SC-002**: Changing one color of a four-color spool leaves the other three, every time.
- **SC-003**: The owner can set the look of a filament in under a minute, once, however many spools of it there are.
- **SC-004**: All of Bambu's Galaxy and Sparkle filaments show colored glitter without any setup, and the owner agrees
  each one they own looks like the real roll.
- **SC-005**: After a sync, no look set by hand has changed and no spool is listed twice.

## Assumptions

- The current drawing is right. This adds no new effects; "glitter shift" is drawn as glitter in more than one color,
  not as color that changes with the viewing angle.
- Bambu's Silk filaments are arranged as follows, confirmed by the owner on 2026-12-29. Gradient: Dawn Radiance, Aurora
  Purple, South Beach. Side by side: Phantom Blue, Mystic Magenta, Neon City, Midnight Blaze, Gilded Rose, Blue Hawaii,
  Velvet Eclipse. This matches Bambu's color codes (M gradient, T side by side). PLA Basic and TPU 90A multi-colors have
  M codes and are taken as gradients.
- The first color is the main one, as today, for matching projects and for the places that can only use one.
- Bambu's color list already gives the gradient and multi-color filaments their colors, so those need no new data.
- The shipped glitter colors are judged from Bambu's product photos. The owner checks them before they're released.
- A Bambu filament is one of brand Bambu Lab. What Bambu's list doesn't have is handled by FR-030.
- Once an update lists a filament that was entered as Not listed, under the same material and color names, it follows the
  listed rules.