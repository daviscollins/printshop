# Contract: what the page is sent

Extends [002's model contract](../../002-a1-support/contracts/printer-models.md). Server and page
are built and restarted together. The demo sends the same shapes.

## `printer.nozzles` replaces `printer.nozzle`

```ts
nozzles?: { which: "" | "main" | "auxiliary"; size: string; made: string }[];
```

- One-nozzle printers: at most one entry, `which` "", from the same readings as before.
- X2D: main first. A nozzle that isn't fitted or described is left out.

## `printer.live`

One-nozzle printers keep `nozzle`. An X2D sends `main` and `auxiliary` instead, each left out if
unknown.

## `printer.units[].feeds`

`"" | "main" | "auxiliary" | "both"`. Always "" on a one-nozzle printer.

## Model descriptions

`nozzles` is on every model on both sides and checked equal by `tests/test_models.py`.

No route is added, and nothing is sent to the printer but the status request.
