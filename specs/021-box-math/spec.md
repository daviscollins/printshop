# Feature Specification: Sums in Number Boxes

**Feature Branch**: `021-box-math`

**Created**: 2027-01-01

**Status**: Draft

**Summary**: Any box that takes a number also takes a simple sum, such as `820-45`, and shows the result when the box is
left.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Take some off the number that's there (Priority: P1)

A spool's card says 820 g are left and a print used 45 g. The owner clicks into the box, types `-45` after the 820 and
moves on. The box now reads 775. Saving stores 775.

**Why this priority**: Working out what's left after using or adding some is the reason for the feature. It saves doing the
sum in one's head or in another app.

**Independent Test**: Open a spool, change the Left box from `820` to `820-45`, move to the next box, and see `775`. Save,
reopen the spool and see `775`.

**Acceptance Scenarios**:

1. **Given** the Left box reads `820`, **When** the owner types `-45` at its end and leaves the box, **Then** it reads
   `775`.
2. **Given** the Left box reads `820`, **When** the owner replaces all of it with `-45` and leaves the box, **Then** it
   reads `775`.
3. **Given** the Left box reads `775`, **When** the owner types `+200` at its end and leaves the box, **Then** it reads
   `975`.
4. **Given** a box holds a sum, **When** the owner presses Enter or the Save button without leaving the box first,
   **Then** the result is what gets saved.
5. **Given** a box holds a plain number, **When** it is left, **Then** nothing about it changes.

---

### User Story 2 - The same in every number box (Priority: P2)

Sums work wherever printshop asks for an amount: a spool's weights and price, a part's count, low mark and price, the
limits and the price per kilogram in Settings, a printer's hours, and the gram counter on the Filament tab. There is also
simple working out that starts from nothing, such as `3*250` for three refills or `1012-232` for a full spool on the scale
less an empty one.

**Why this priority**: A box that takes sums beside one that doesn't would be a surprise. The first story is useful on its
own without this.

**Independent Test**: In each box listed in FR-001, type a sum, leave the box and see the result.

**Acceptance Scenarios**:

1. **Given** an empty price box, **When** the owner types `3*7.50` and leaves it, **Then** it reads `22.5`.
2. **Given** a Settings box that saves as soon as it is left, **When** the owner types a sum and leaves it, **Then** the
   result is saved, once.
3. **Given** a phone or tablet, **When** the owner taps a number box, **Then** it works as it always did, without sums.

---

### User Story 3 - A sum that doesn't work out changes nothing (Priority: P3)

The owner mistypes, or takes off more than there is. The box keeps what was typed and says it isn't right, and what was
saved before stays as it was.

**Why this priority**: The numbers are the record of what is on the shelf. A slip must not quietly become a wrong weight.

**Independent Test**: Type `820-` or `820-900` in the Left box, try to save, and see that the spool still has its old
weight.

**Acceptance Scenarios**:

1. **Given** the Left box reads `820`, **When** the owner makes it `820-` and leaves it, **Then** the text stays as typed,
   the box is marked as wrong, and saving is refused.
2. **Given** the Left box reads `820`, **When** the owner makes it `820-900` and leaves it, **Then** the result is treated
   as any other number below zero would be: it is refused, and nothing is turned into zero on its own.
3. **Given** a box marked as wrong, **When** the owner corrects it and leaves it, **Then** the mark is gone and saving
   works.

### Edge Cases

- A box that holds only `-45` or `+45` counts from the number it held when the owner went into it. If it was empty, it is
  refused.
- Several steps in one box, such as `820-45-12`, work. Times and divide go before plus and minus.
- Dividing by zero, letters, and a sum with no number after its last sign are refused.
- A result with many decimals, such as `100/3`, is rounded to two. A box for a whole number, such as how many parts there
  are, refuses a result that isn't whole.
- Spaces are ignored, and `x`, `×` and `÷` mean what they look like.
- A decimal comma is read the way the box reads it today: sums add nothing to how numbers are written.
- While a sum is half typed in the gram counter, which filters as you type, the filter keeps its last whole number.
- If the saved number changes while the owner is in the box, for instance because the printer reported a new weight, `-45`
  counts from the number that was showing when they went in.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: These boxes MUST accept a sum:
  - Filament: left, full spool, price, on the scale, empty spool, used some, left on a finished roll, and the gram counter.
  - Equipment: how many, running low at, and price, both when adding a part and when changing one.
  - Settings and setup: running low under, on the edge at, usual price for 1 kg, and the hours on a printer's screen.
- **FR-002**: A sum MUST allow `+`, `-`, `*`, `/` and decimal numbers, with times and divide done first. Brackets,
  percentages and units are not part of it.
- **FR-003**: Leaving a box that holds a good sum MUST replace the sum with its result.
- **FR-004**: A sum that starts with `+` or `-` MUST count from the number the box held when the owner went into it.
- **FR-005**: Enter, Save and anything else that uses the number MUST use the result, even if the box was never left.
- **FR-006**: Only the result MUST ever be saved. The sum itself is not kept.
- **FR-007**: A result MUST pass the same limits as a number typed in directly (lowest, highest, whole numbers, required),
  with the same refusal when it doesn't.
- **FR-008**: A sum that can't be worked out MUST be left as typed, marked as wrong, and MUST NOT change what is saved.
- **FR-009**: A plain number MUST behave exactly as it does today.
- **FR-010**: Sums are for computers. On a phone or tablet every box in FR-001 MUST stay as it was, with the same keyboard.
- **FR-011**: The feature MUST add no words, buttons or help text to the page beyond what a refused value needs, and the
  boxes MUST keep their size and alignment.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Taking an amount off a spool needs no mental arithmetic and no other app: the owner types the amount and a
  minus sign.
- **SC-002**: Every box listed in FR-001 gives the same result for the same sum.
- **SC-003**: No sum that is mistyped or out of limits ever changes a saved number.
- **SC-004**: Entering plain numbers takes the same steps as before.

## Later

- **Sums on a phone.** The number keys there have no `+` or `-`. Small sign keys by the box while it's being typed in, or the
  full keyboard with its extra tap, would make them possible. Left for a later version.

## Assumptions

- Both ways of taking some off are wanted: typing `-45` after the number that's there, and replacing it with `-45`. No box
  here takes a number below zero, so a leading minus has no other meaning.
- A leading `+` counts from the old number too, so that it mirrors the minus.
- The "Used some (g)" box and its Subtract button on a spool stay. Sums are another way to the same end, not a
  replacement.
- Dates, names, addresses, codes and search boxes are not number boxes and are left alone.
- Nothing about saved data changes.
