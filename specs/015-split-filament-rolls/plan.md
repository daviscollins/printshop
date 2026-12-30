# Plan: Dual Color Filament in the AMS

**Spec**: [spec.md](spec.md)

Page only; no saved data or server change.

- `filament/paint.ts`: side by side means exactly two colors, so more are drawn as a gradient. A wound roll gets
  alternating 2.5 px stripes in place of the color shift.
- `filament/RollFill.svelte` (new): the same, as an SVG fill for the equipment drawings, in place of `stops()`.
- `printer/Ams.svelte`: the filament on its way out is half of each color.
- `filament/LookFields.svelte`: the choice is offered at two colors and reads Dual color.
- Unchanged: spools seen face on (shelf, AMS lite), boxes and swatches of two colors.
- Demo: Blue Hawaii takes the Silk Purple's AMS slot, so the roll can be seen.

**Constitution**: no departures. The look was chosen from mockups; it's tried on the dev demo before landing.
