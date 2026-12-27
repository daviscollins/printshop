# Feature Specification: README Cleanup

**Feature Branch**: `005-readme-cleanup`

**Created**: 2026-12-27

**Status**: Done

**Input**: User description: "Lets clean up the README, particularly the What you need to set it up section, which is very wordy and hard to follow"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Check I have what's needed, then install (Priority: P1)

Someone who owns a Bambu Lab printer reads "What you need to set it up" to decide whether they can run printshop, gathers what it asks for, and installs it. They can tell at a glance what is required, what is optional, and what to do next, in the order they will do it.

**Why this priority**: This is the section the request names. A reader who gets lost here never gets printshop running.

**Independent Test**: Read only this section and list what is needed, what is optional, the install commands and the address to open. Compare the list with the current README.

**Acceptance Scenarios**:

1. **Given** a reader with a supported printer and a Mac, **When** they read the section, **Then** they can tell what to have ready before running anything.
2. **Given** a reader with everything ready, **When** they follow the section from top to bottom, **Then** each step comes before anything that depends on it, and none sends them back up.
3. **Given** a reader who only wants printshop at home, **When** they read the section, **Then** they can skip the domain, proxy and https details without missing a required step.
4. **Given** a reader looking for where a printer shows its IP address, access code or serial number, **When** they look for their model, **Then** they find it without reading through the instructions for other models.

---

### User Story 2 - Judge support and risk (Priority: P2)

A reader checks whether their printer and AMS are supported, whether they are in beta, and, if they own beta hardware, how to report back.

**Why this priority**: It decides whether to start at all, and the reports are how hardware gets out of beta.

**Independent Test**: For each supported printer and AMS, find out from the README whether it is in beta, and where to report results and what to include.

**Acceptance Scenarios**:

1. **Given** a reader with any supported printer and AMS, **When** they look them up, **Then** "supported" and "beta" are unambiguous for each.
2. **Given** an owner of beta hardware, **When** they want to help, **Then** they find what to report and what to leave out of a public report.

---

### User Story 3 - Understand the rest of the page (Priority: P3)

A visitor reads the rest of the README and gets what printshop is and where to go next without repetition or detail that gets in the way.

**Why this priority**: The request asks for a general cleanup, but the rest of the page is less of a problem than the setup section.

**Independent Test**: Read the page through and note anything said twice, out of place, or hard to parse on first reading.

**Acceptance Scenarios**:

1. **Given** the cleaned page, **When** a visitor reads it through, **Then** no instruction or fact is stated twice.
2. **Given** an existing link into the page, **When** it is followed, **Then** it still lands on the right section.

### Edge Cases

- A reader on something other than a Mac: the address to open, what needs a reverse proxy, and that https at home is Mac-only must stay clear.
- A reader whose instance can be reached from the internet through their own proxy: the warning about the required header and web address must stay prominent. Losing it could give strangers owner access.
- A reader with an A1 or A1 mini: the LAN Only advice is untested and must still say so.
- A reader whose Bambu account uses an authenticator app: they must learn this is unsupported before installing.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The setup section MUST be organized so a reader can separate, by headings or layout alone: what is required, what is optional, how to install, and how to open it from other devices.
- **FR-002**: The setup section MUST present requirements and steps in the order a reader uses them.
- **FR-003**: Each printer connection detail (IP address, access code, serial number) MUST be findable by printer model.
- **FR-004**: Every fact a reader needs to act on MUST survive: supported printers and AMS units, what is in beta, where each detail is found, the Bambu sign-in limits, the optional projects folder and domain, the install and https commands, the addresses, the reverse proxy and header requirement, and where to change settings later.
- **FR-005**: Each fact and instruction MUST appear only once on the page.
- **FR-006**: Explanation that a reader does not need in order to set up MUST be cut or shortened.
- **FR-007**: The warning about exposing printshop through one's own proxy MUST stand apart from the surrounding text.
- **FR-008**: The request for beta testers MUST remain, with what to check and the reminder to leave out the access code and serial number.
- **FR-009**: The rest of the README MUST get a light pass for wordiness and repetition, keeping its sections, their order, the screenshots and the license notice.
- **FR-010**: Statements about behavior MUST agree with what setup and printshop actually do and with the working manual.
- **FR-011**: The README MUST NOT gain secrets or details of any one installation.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The setup section, about 650 words today, is at most 450 words.
- **SC-002**: A reader can name every requirement for their printer within 1 minute of reaching the section.
- **SC-003**: 100% of the facts listed in FR-004 and FR-008 are still on the page.
- **SC-004**: No paragraph in the setup section runs longer than 3 sentences.
- **SC-005**: The owner reads the rendered page and approves it as easy to follow.

## Assumptions

- This is a cleanup, not the wider README rewrite around the project's purpose that the owner mentioned earlier. The page keeps its overall shape, and nothing new is added to it.
- The setup detail stays on the README and is tightened, not moved to another document.
- The audience is someone comfortable running a few terminal commands, not necessarily a developer.
- Only documentation changes. printshop's behavior, the setup script and the screenshots are unchanged.
- Under the constitution, a change to documents alone needs no trial on the dev demo; the owner still sees the rendered page before it lands.
