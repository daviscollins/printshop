# Feature Specification: Faster Preview of the Running Print

**Feature Branch**: `007-faster-live-preview`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "The 3D preview of the running print on the desk should appear faster"

## Clarifications

### Session 2026-12-27

- Q: Where is it noticeably slow? → A: On a Mac, at home.
- Q: How should the preview appear once it's ready? → A: With a quick fade of about 0.3 seconds and no wait before it. (Today it waits 0.25 seconds, then fades in over 0.9.)
- Q: What should a slow connection show while the model downloads? → A: Leave slow networks out. This spec covers home.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The part is there when the desk is (Priority: P1)

A print is running. The owner opens printshop on a Mac at home, as they do many times a day, and the part stands on the mat almost as soon as the desk shows, instead of arriving after the rest of the page has settled.

**Why this priority**: It is the everyday case. As measured, a typical model takes about 1.4 seconds to be fully visible, and 1.15 of those are a set wait and a slow fade, not work.

**Independent Test**: With a made-up running print of a file this browser has shown before, open the page and time it from the start of loading until the part is fully visible.

**Acceptance Scenarios**:

1. **Given** a running print of a typical model that this browser has shown before, **When** the owner opens the page, **Then** the part is fully visible within 0.6 seconds.
2. **Given** the part is ready to be drawn, **When** it appears, **Then** it starts fading in right away and is fully visible about 0.3 seconds later.
3. **Given** the part is appearing, **When** the owner watches it, **Then** it fades in softly, already at the height printed so far, without a flash, a jump or a glimpse of the whole model.
4. **Given** "No animations" is on, **When** the part is ready, **Then** it shows at once, without a fade.

---

### User Story 2 - The first look is quick too (Priority: P2)

The owner starts a print of a new file, or opens printshop for the first time after an update. The model has to be fetched, or the graphics have to be prepared again, and the part still arrives without a noticeable gap.

**Why this priority**: It happens far less often than User Story 1, but it is the slowest case at home.

**Independent Test**: Repeat the first story's test with a browser that has never opened printshop, and with graphics that have to be prepared from scratch.

**Acceptance Scenarios**:

1. **Given** a browser that has never shown the file, **When** the owner opens the page on the home network, **Then** the part is fully visible within 1.2 seconds.
2. **Given** the graphics have to be prepared from scratch, **When** the owner opens the page, **Then** the part is fully visible within 1 second if the file is already there.
3. **Given** the part isn't ready yet, **When** the owner looks at the mat, **Then** the faint light still shows where it will stand, and gives way to the part without both being bright at once.

---

### Edge Cases

- The largest model the preview takes (16 MB): it may take a little longer, within the limit in SC-002.
- The print changes to another file while the page is open: the new part appears as quickly as on opening the page, counted from when the page learns of it.
- The Equipment tab shows the same preview inside the printer: it appears the same way there.
- The file can't be read, or the device can't show 3D: the light goes out and nothing else changes, as today.
- The page is opened in a background tab, or a card covers the desk: nothing is drawn until the desk can be seen, as today.
- No print is running, or its file isn't known: nothing is prepared that slows down the rest of the page.
- A slow connection: no worse than today. The download itself isn't made shorter.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The preview MUST start to appear as soon as its first complete picture is ready, with no added wait.
- **FR-002**: It MUST fade in over about 0.3 seconds, on the desk and on the Equipment tab alike, and follow the motion settings.
- **FR-003**: From its first visible moment, the part MUST be cut at the height printed so far and stand where it stays. Any softening of its edges after that MUST NOT read as a flicker or a jump.
- **FR-004**: Preparations that don't depend on each other MUST NOT wait for each other.
- **FR-005**: A file this browser has kept MUST NOT be downloaded again.
- **FR-006**: The faint light on the mat MUST stay for as long as the part isn't ready, and give way to it.
- **FR-007**: The finished preview MUST look the same as today: same shape, colors, light, sharpness, size and place.
- **FR-008**: The rest of the page MUST NOT appear later or respond more slowly because of this.
- **FR-009**: What guests may see MUST NOT change: a secret project's model is neither shown nor fetched for them.

## Success Criteria *(mandatory)*

### Measurable Outcomes

Times run from the start of loading the page until the part is fully visible, on an Apple silicon Mac at home, as the median of at least five loads. "Typical" is a 5 MB file with 300,000 triangles.

| | Situation | Today | Target |
|---|---|---|---|
| **SC-001** | Typical model, shown before | 1.4 s | at most 0.6 s |
| **SC-002** | Largest models (about 15 MB, 850,000 triangles), shown before | 1.6 s | at most 0.8 s |
| **SC-003** | Typical model, graphics prepared from scratch | 1.9 s | at most 1.0 s |
| **SC-004** | Typical model, first time in this browser, 100 Mbps home network | 1.95 s | at most 1.2 s |

- **SC-005**: A still picture of the finished preview can't be told apart from one taken before the change.
- **SC-006**: The desk itself, without the part, shows no later than it does today.
- **SC-007**: The owner, trying it on the dev demo in Safari, says the part no longer keeps them waiting.

## Assumptions

- The measurements behind these figures, and how they were taken, are in [research.md](research.md).
- They come from a Mac mini, not from the Mac the owner noticed it on, and none reached the "few seconds" the owner described. SC-007 is there because of that gap.
- Slow connections, access from away from home, and phones and tablets have no target here. The shorter wait and fade reach them anyway.
- The faint light from spec 006 stays as it is, apart from keeping step with the new fade.
- How soon the page learns that a print has started (it asks every few seconds) isn't part of this.
- The 3D view in a project's card isn't part of this, though it may gain from the same work.
- The dev demo's models are small, so the larger ones are timed with a made-up large model.
