# Contract: what the page is sent

Extends [004's](../../004-x2d-support/contracts/printer-state.md). Server and page are built and
restarted together. The demo sends the same shapes. Other printers' data doesn't change, apart from
the model fields.

## `printer.tools`

Only on a printer with a rack. Always one entry for each position, in order.

```ts
tools?: {
  n: number;                 // 1 to 9 or 7, as on the printer
  state: "head" | "rack" | "empty" | "unknown";
  printing: boolean;         // on the head, with a print running and no tool change under way
  kind: "print" | "cut" | "other" | "";
  size: string;              // "0.4", or "" if not reported
  made: string;              // "hardened steel", …, or ""
  flow: "" | "high";
  thick: boolean;            // made for 2.85 mm filament
  temp: number | null;
  hours: number | null;
  from: string;              // the slot feeding it, like "32-4", or ""
  outside: Look | null;      // filament that reaches it without an AMS
}[];
```

- At most one tool has `state` "head", and at most one is `printing`.
- "empty" only when the printer says the position is empty. Not described is "unknown".
- `from` and `outside` are never both set.
- `printer.nozzles` is empty on these printers.

## `printer.live`

`nozzle` is the temperature of the tool on the head, and is left out when there is none.

## `printer.units[]`

- `model` can be `AMS 3H` or `AMS 3P`. The built-in unit comes first, then the external ones.
- `built_in: boolean`, new on every unit.
- `slots` has 9 or 7. `feeding` is true on at most one slot of all units.
- `zones`, new, only when there are two:

```ts
zones?: { slots: number[]; humidity: number | null; temp: number | null; drying: number }[];
```

  `slots` are numbered as on the printer (6 and 8, where the report says 5 and 7). With two zones the
  unit's own `humidity` and `temp` are null and `drying` is 0. With one, they hold that zone's.
- `feeds` gains `"tool1"`, for an external unit on these printers.

## `parts[]`

- `kind` can be `"tool"`, with `position`, `for_thick` and `hours`.
- **`sn` is taken off before sending, for the owner too.** `state.py` sends parts as they are saved, so
  this needs doing there, and a test.
- Guests get what they get for other parts: no note, price or link.

## `care.tasks[]`

- `left` can be null: due only when the printer says so. `unit` is then `"asked"`, also once it is due, and
  `every` "when the printer asks".
- `unit` can be `"hours"`, with `count` the hours printed since.
- `says` is true for any job whose warning is showing, not only the Z screws.

## `found`, for an installation saved as another model

```ts
found?: ModelId;   // the serial number's model, when it isn't the one saved
```

Owner only, never guests. Switching uses the existing `POST` that saves the printer in setup, with
`{ model }` alone, which keeps the connection. No route is added.

## Model descriptions

`tools` and `own_ams` (`ownAms` on the page) are on every model on both sides, checked equal by `tests/test_models.py`.

Nothing is sent to the printer but the status request.
