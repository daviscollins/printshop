# Feature Specification: Sealed Refills

**Feature Branch**: `018-sealed-refills`

**Created**: 2026-12-30

**Status**: Draft. To be built once the Rust server's trial is over and it has been released.

**Summary**: A sealed spool says whether it's a refill, which still needs a spool to go on, and putting it on one opens it.

## Background

Filament is sold on a spool or as a refill, a bare roll that goes onto a reusable spool. While it's sealed, that decides
whether it can be loaded as it is or needs an empty spool first. Once it's open there's nothing left to tell apart: it's on
a spool.

An imported order already says which spools are refills, and printshop saves it. The only trace the owner sees is the word
"Refill." in the spool's notes, which stays there after the refill is on a spool. A spool added by hand can't say it at all.

## Words used here

- **Refill**: filament that isn't on a spool yet.
- **Unopened**: Sealed or On the way.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See which sealed ones are refills (Priority: P1)

The owner imports an order with refills and spools in it. On the shelf, the sealed refills say that they are, so the owner
knows which ones need an empty spool before they can be used.

**Why this priority**: This is what the mark is for, and orders already supply it.

**Independent Test**: Import an order with a refill and a spool of the same color, and tell them apart on the shelf without
opening either card.

**Acceptance Scenarios**:

1. **Given** an order with a refill and a spool of one color, **When** it's added as already here, **Then** the shelf shows
   one as a sealed refill and the other as sealed.
2. **Given** the same order added as on the way, **When** it's marked as arrived, **Then** the refill is still a refill.
3. **Given** a refill imported before this feature, **When** it's still unopened, **Then** it shows as a refill with nothing
   to redo.

---

### User Story 2 - Putting a refill on a spool opens it (Priority: P1)

The owner takes a refill out of its bag and puts it on a reusable spool. Saying so on its card is enough: printshop marks it
open. If the owner loads it into the AMS without saying anything, that says it too.

**Why this priority**: Without it the mark goes stale, or the owner has to record one act twice.

**Independent Test**: Mark one sealed refill as on a spool on its card, and load another into the AMS. Both end up open and
neither is called a refill any more.

**Acceptance Scenarios**:

1. **Given** a sealed refill's card, **When** On a spool is chosen, **Then** its status on the card changes to Open at once,
   and saving stores both, with today as the date it was opened.
2. **Given** that card before saving, **When** Refill is chosen again, **Then** the status goes back to Sealed.
3. **Given** a sealed refill, **When** it's loaded into the AMS, recognized by its tag or picked for the slot by hand,
   **Then** it's open and on a spool, with nothing asked.
4. **Given** a sealed refill, **When** its status is set to Open, **Then** it counts as on a spool, with nothing else to set.

---

### User Story 3 - Say it when adding a spool by hand (Priority: P2)

The owner adds a sealed spool in the Add spool dialog and says whether it's a refill.

**Why this priority**: Needed for other brands and anything bought without importing an order, but orders cover the rest.

**Independent Test**: Add a sealed refill by hand and find it marked on the shelf.

**Acceptance Scenarios**:

1. **Given** the last step of Add spool with Sealed or On the way chosen, **When** it's shown, **Then** it offers On a spool
   and Refill, with On a spool chosen.
2. **Given** that step, **When** Open is chosen, **Then** the choice isn't there.
3. **Given** Refill was chosen, **When** the spool is added, **Then** it shows on the shelf like one from an order.

### Edge Cases

- **A sealed spool that was wrongly marked as a refill**: choosing On a spool opens it, as for any sealed refill. The owner
  sets the status back to Sealed, which clears the opened date, and it stays marked as on a spool.
- **A refill that was opened by mistake**, for example by picking it for the wrong slot: once its status is set back to
  Sealed, it's a refill again. Only the owner choosing On a spool takes the mark off for good.
- **A refill on the way** that's marked as on a spool is a correction to the order, since it isn't here to be opened. It
  stays On the way.
- **A sealed spool marked as a refill** stays sealed.
- **A refill weighed at less than full, or that some was used from**, becomes open, as a sealed spool does today, and so
  counts as on a spool.
- **Bambu's library reports a refill as in a printer** although its status is still Sealed: it's opened.
- **A refill and a spool of the same filament are both sealed, and one is loaded** for the first time: printshop picks
  between them as it does today. It can't know which was put in, so the owner can correct it on the cards.
- **Two entries turn out to be one spool**: the mark is kept if either had it.
- **"Add another like this"** starts with the same choice as the spool it copies.
- **A finished spool** doesn't mention refills. The next refill on the same reusable spool is a new entry, as in
  [006](../006-filament-usage/spec.md).

## Requirements *(mandatory)*

### Functional Requirements

**The mark**

- **FR-001**: Every unopened spool MUST be either on a spool or a refill. One that nothing is known about counts as on a
  spool.
- **FR-002**: An open, loaded or finished spool MUST NOT be shown as a refill anywhere, apart from what its notes say.
- **FR-003**: Each spool MUST have its own mark, also when several are added from one line of an order.

**Where it comes from**

- **FR-004**: Spools added from an order MUST take the mark from what the order says, whether they're on the way or already
  here, and keep it when they arrive.
- **FR-005**: Refills saved by earlier versions MUST show as refills while they're unopened.
- **FR-006**: The Add spool dialog MUST offer the choice for Sealed and On the way, starting at On a spool, and not for Open.
- **FR-007**: A spool's card MUST offer the choice while its status is Sealed or On the way, and go on offering it until the
  card is saved when it was the choice that changed the status to Open. Otherwise it MUST NOT.
- **FR-008**: An order MUST NOT add the word "Refill." to a spool's notes any more. Notes that already have it MUST be left as
  they are.

**Opening**

- **FR-009**: Marking a sealed refill as on a spool MUST make it open and, unless it already has an opened date, record today.
- **FR-010**: The card MUST show that change of status before it's saved, and undo it if the choice is undone.
- **FR-011**: A refill that's loaded in a printer MUST become open without a question, however printshop learned that it's
  loaded.
- **FR-012**: Marking a refill that's on the way as on a spool MUST NOT change its status.
- **FR-013**: Opening a refill in any other way than by choosing On a spool MUST keep the record that it came as one, so that
  setting it back to Sealed restores it.
- **FR-014**: Setting a spool back to Sealed on its card MUST clear its opened date, shown before it's saved, so a mistake
  doesn't leave a wrong date behind for when it's really opened.

**Showing it**

- **FR-015**: The shelf MUST tell a refill from a spool in words, for sealed ones and those on the way, without the card being
  opened.
- **FR-016**: Searching the shelf for "refill" MUST find the unopened refills.
- **FR-017**: Refills MUST count as the same filament as spools in stock, running low and the Sealed and On the way filters.
- **FR-018**: Guests MUST see the mark wherever they see that a spool is sealed, and MUST NOT be able to change it.
- **FR-019**: The mark MUST NOT be sent to Bambu or the printer.

### Key Entities

- **Spool**: gains nothing new for orders, which already save whether it came as a refill. Now the owner can set it, and it's
  shown while the spool is unopened. Its status decides whether it still matters.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With refills and spools of the same color on the shelf, the owner can say which sealed ones need an empty spool
  without opening a card.
- **SC-002**: After importing an order, no spool needs its mark set by hand if the order says which ones are refills.
- **SC-003**: Recording that a refill went on a spool takes one choice and Save, or nothing at all when it's loaded into the
  AMS.
- **SC-004**: No open, loaded or finished spool is marked as a refill on any screen.
- **SC-005**: Adding a sealed spool that isn't a refill takes no more steps than today.

## Assumptions

- Nothing is built until the Rust server has been released. Until then only fixes and documents go to `dev`.
- The words on the choice are "On a spool" and "Refill". How a sealed refill looks on the shelf, beyond the words, is decided
  from pictures while planning.
- The order review goes on showing which lines are refills. A wrong one is corrected on the spool's card.
- Bambu's library isn't expected to say whether a spool is a refill, so sealed spools that come from there count as on a spool
  until the owner says otherwise.

### Out of scope

- Counting empty reusable spools, or warning when there are more refills than spools to put them on.
- Guessing the weight of the empty spool a refill was put on.
- A filter button for refills.
