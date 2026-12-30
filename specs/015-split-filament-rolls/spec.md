# Feature Specification: Dual Color Filament in the AMS

**Feature Branch**: `015-split-filament-rolls`

**Created**: 2026-12-29

**Status**: Draft

**Summary**: Dual color filament, such as Blue Hawaii, is drawn in the AMS with both colors on every winding, and is
called dual color instead of color shift.

## Background

[014](../014-filament-looks/spec.md) draws a side by side filament on a roll as its first color, with the other coming
out where the light falls, and calls it a color shift. The real strand is two thin filaments extruded together, one color on
each half: both colors are there all the time, and neither changes with the light. The spool on the shelf is close enough as it is;
the roll in the AMS is not.

This replaces what 014 says about rolls (the last part of FR-018), the name "Color shift", and side by side with more
than two colors.

## Clarifications

### Session 2026-12-29

- Q: How do the colors lie on a roll in the AMS? → A: Both on every winding, as fine stripes.
- Q: What replaces the name "Color shift"? → A: Dual color.
- Q: How many colors can this type have? → A: Two. It's two thin filaments extruded together.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The AMS shows both colors (Priority: P1)

The owner loads Blue Hawaii and looks at the desk. The roll in the AMS shows both colors, as the real one does, whatever
the lamp is doing.

**Why this priority**: This is the drawing that's wrong.

**Independent Test**: With a Blue Hawaii spool loaded, look at its slot with the lamp on and off and after moving it.

**Acceptance Scenarios**:

1. **Given** a loaded side by side spool, **When** the desk is shown, **Then** both colors are plain to see on its roll.
2. **Given** that roll, **When** the lamp is moved, tilted or turned off, **Then** neither color appears, disappears or
   moves.
3. **Given** a gradient, single-color or glitter spool, **When** the desk is shown, **Then** it looks as it did before.

---

### User Story 2 - The words match the filament (Priority: P2)

On a spool card for another brand, the choice between the two arrangements names this one for what it is.

**Why this priority**: The name is wrong, but it's only seen when a look is being set.

**Independent Test**: Open the card of a two-color spool of another brand and read the choice; do the same while adding
one.

**Acceptance Scenarios**:

1. **Given** that card or the describe step, **When** the arrangement is offered, **Then** it reads Gradient and
   Dual color.
2. **Given** a filament with one color, or three or more, **When** its card is open, **Then** Dual color isn't offered.
3. **Given** a filament saved as a color shift before this change, **When** it's shown, **Then** it has the new name and
   drawing with nothing to redo.

### Edge Cases

- **A nearly empty roll** is small and still shows both colors.
- **A third color added** to a dual color filament makes it a gradient.
- **A look already saved as side by side with three or more colors** is drawn as a gradient; its colors are kept.
- **A small drawing**, such as the slot's level on the minimal desk or a tower in the equipment drawings, stays
  recognizable.
- **Glitter, silk shine and glow** still show on top of both colors.
- **Dark pairs**, such as black and red, stay distinguishable.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A dual color filament's roll in the AMS MUST show both colors at once as fine, hard-edged, alternating
  stripes across its width, one pair to a winding.
- **FR-002**: Light MUST only shade and shine on that roll, never bring out or hide a color.
- **FR-003**: Every other drawing of an AMS (minimal desk, equipment) MUST agree with the desk's.
- **FR-004**: The shelf's spools, boxes and swatches MUST look as they do today.
- **FR-005**: The app MUST NOT call a side by side filament a color shift, on the page or in its documents.
- **FR-006**: Saved two-color looks MUST keep working unchanged.
- **FR-007**: Dual color MUST be offered only for a filament with exactly two colors.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner, comparing the drawn roll with the real Blue Hawaii spool, agrees it's the same kind of filament.
- **SC-002**: With the lamp in any position or off, both colors are visible on every dual color roll.
- **SC-003**: No screen uses the words "color shift".

## Assumptions

- "The AMS" means every drawing of filament loaded in one. The A1's AMS lite shows its spools face on, like the shelf,
  so it keeps matching the shelf.
- Gradient filaments are unaffected.
- Which filaments are side by side doesn't change from 014.
