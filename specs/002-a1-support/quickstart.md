# Quickstart: checking A1 support

Nothing here touches the real printer or data.

## Checks
```sh
cd web && npm run check && npm test
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

## On the dev demo (`./dev-site.sh`, then https://printshop-dev.local)

1. Fresh install, pick A1: AMS lite is offered first. Pick P2S: it isn't offered.
2. Finish for an A1 with a lite: the desk shows the lite stand as in the
   [desk contract](./contracts/desk.md), on a computer and a phone. No humidity or chamber.
3. Equipment: an A1 with the lite beside it. Upkeep has rails, no rods and no desiccant.
4. Add accessory: only A1 and lite hardware, and the A1 as the printer.
5. Redo setup with an AMS 2 Pro: the lite goes to storage and the desiccant job appears.
6. Switch to P2S and back: the right units, plate and hotend return each time.
7. Wizard with the demo's A1 serial and P2S picked: it says it found an A1.

## Tests must cover
- A1 reports that hold only changes, with a lite, including an emptied slot.
- A lite with and without `info`.
- `030` refused; an "A1 mini" part not counted as A1.
- Model changes in both directions, and a P2S installation unchanged.
