# Data Model: The Server in Rust

The files stay as they are. This says what each holds, what the new server calls it, and what must hold when it's changed. The
fields themselves are written down once, in `server/rules/src/`, and [web/src/types.ts](../../web/src/types.ts) says what the page
gets.

## Files in `data/`

| File | Holds | If it can't be read | Kept private (0600) |
|---|---|---|---|
| `library.json` | spools, looks, parts, orders, which slot has which spool, the running-low weight | the server doesn't start | |
| `printer.json` | connections: the first at the top, others under `more`, removed ones under `removed` | as if there were none, and set aside at the next change | yes |
| `bambu.json` | the Bambu token | as if signed out | yes |
| `auth.json`, `invite.json` | public keys, fingerprints of sessions and guest links; the one-time link | as if there were none | yes |
| `care.json` | upkeep done, counters, hours from the printers' screens | set aside | |
| `history.json` | past prints from the Bambu account, by its number for them | set aside | |
| `prints.json` | prints that printshop saw, oldest first | set aside | |
| `saves.json`, `models.json` | saved copies by path; what was read from each model by its fingerprint | set aside | |
| `favorites.json`, `updates.json` | as named | set aside | |
| `ideas.json` | which of Bambu's Ideas were already added | ideas aren't read until it's repaired | |
| `settings.json` | what was chosen in Settings | defaults ([see research](./research.md#7-data-files)) | |
| `backups/`, `saves/`, `thumbs/`, `photos/` | daily library backups, copies, pictures | | |

In the projects folder, only `project.json` in each project is ever written.

**For every file**

- Replaced in one step, after it's safely on the disk.
- Fields that aren't known are kept, in their place.
- A field that's missing means what it means today. It isn't added unless something sets it.
- "Set aside" is a rename to `<name>.unreadable-<date>-<time>.json`.
- `auth.json` is read every time, so that `passkey.sh reset` works at once.

## Main types

| Type | Is | Notes |
|---|---|---|
| `SpoolState` | `Ordered`, `Sealed`, `Open`, `Finished` | a sealed one weighs what a full one does |
| `Tray` | `Empty`, `Unnamed`, `Loaded(Filament)` | only a loaded one has a filament |
| `Model` | the seven printers | adding one means the compiler lists what has to be said about it |
| `Nozzles` | `One`, `Two(names)`, `Rack(count)` | instead of asking in several ways |
| `Ams` | six kinds, or unknown | the built-in ones know where their slots are reported |
| `PrinterId`, `SpoolId`, `PartId`, `SlotId` | text, each a type of its own | one can't be given where another belongs |
| `Known` | all a printer has said | reports are merged into it as they come, since firmware adds fields |
| `Time` | seconds since 1970, given to the rules | the rules never look at a clock |

Files hold what they always held, so an impossible combination in one, such as a sealed spool that was opened, is read as today's
server reads it.

## Who is asking

| `Visitor` | How | May |
|---|---|---|
| `Owner` | any request from home, or a passkey session | everything |
| `Guest` | a session from a guest link that still exists | look, without secrets, costs, serials or codes |
| `Stranger` | anyone else at the public address | sign in, and open a file link that hasn't run out |

A guest's answer is a type of its own with fewer fields, made from the owner's. A new field is missing from it until someone adds
it, where today it's there until someone takes it out.

## Events

Each is one case of `Event`. `Shop::apply` has one place for each, listing all that follows.

| Event | What follows, as today |
|---|---|
| A printer was connected or changed | hours claimed for its serial; its follower starts again |
| Its model was changed | its upkeep; its fitted parts swapped |
| Its model was corrected | past prints and upkeep moved to the right model |
| Its AMS was picked | that AMS listed as equipment |
| It was removed | its follower stops; its parts put away; its running print given up |
| It came back | its parts taken out again |
| It reported | counters, spools, AMS units, tools, the print log, spools that ran out |
| The Bambu account was read | spools, then past prints, then ideas; a failure in one leaves the others |
| The projects folder was read | files, saved copies, notes carried along with renamed files |
| The owner changed something | the change, or a message and no change |
| The server started | an installation from before there was a setup gets its printer; followers start |
| A printer connected or dropped off | what the desk says about it; its fingerprint saved the first time |
| A printer was asked for everything | the time, since a P1S is asked at most once in five minutes |
| A passkey was used or added, or a guest came, came back or left | sign-ins, which are saved before the answer |

## What follows a change

`Effects`, done by the program and never by the rules: save these files, connect or stop this printer, ask Bambu soon, read the
projects folder soon. Saving comes before the answer is sent.
