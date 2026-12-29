# Checking It: Hours Already on the Printer

## Setup

Before changing anything, take the "before" pictures on the demo at 1280 and 375 wide: the hour meter, Settings under
"Connections" with one and with two printers, and the wizard's account step.

In the `next` worktree:

```bash
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

```bash
cd web && npm run check && npm test
```

```bash
./dev-site.sh
```

Then open `https://printshop-dev.local`, or `http://localhost:8095` on the Mac.

## 1. Entering it (US1)

1. Settings: enter 968. The meter shows 968.0, and the line under it says it's from the printer's screen, with today's date.
2. This month, prints, finished, filament and the longest print are as before.
3. Enter 10: it says both numbers and asks. "Go back" leaves 968, and "Use 10" saves it.
4. Clear the field: the meter is as it was at the start.
5. As a guest: the same total, and nothing to change it with.
6. Tests: each line of the contract's table of typed numbers, and that a refused one leaves the file as it is.

## 2. Never twice (US2)

Tests only, with made-up histories:

1. 968, then 300 older hours: still 968, and the number of prints goes up.
2. A print after the reading that's in both the log and the account, or comes in late: added once.
3. A print that was running at the reading: only its time after it.
4. Every line of the table under [Whose it is](./data-model.md#whose-it-is).

## 3. In setup (US3)

1. Demo, fresh start: add a printer, skip the connection and the account. The last step asks, and says where on that model's
   screen to look. "Skip" is one click, and nothing is saved.
2. Again, signing in: the step says how many hours were found.
3. Add a second printer: the step is about that one.
4. Settings, "Change" on a printer: no such step.
5. Delete a printer with a reading and add it again: the step isn't shown, and the meter has its hours.

## 4. Upkeep (US4)

On the demo's H3C, enter 1300: the air filter has 140 hours left, and its card says 1300 hours in total.
Mark it as done: 1440 left. No other job's date changes.

## 5. How it looks

1. Measure: the field in Settings shares its right edge and width with the other amounts, within 1 px, at 375 and 1280.
2. The meter with 0.0, 968.0, 12345.6 and 100000.0: the digits stay inside it.
3. The keyboard alone, and a screen reader's name for the field with two printers.

## 6. On the real one, only looking

After the owner has approved it and it's deployed for other reasons: the meter and every other number are as before, as there's
no reading (SC-005). Whether to enter one there is up to the owner.

## Done

Before and after pictures in the chat, then the owner tries it on the demo and approves. After the release, julz24 is asked on
the issue whether the total is right (SC-007).
