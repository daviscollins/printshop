# Contracts

## GET /api/usage

```json
{
  "since": 1797500000,
  "lines": [
    {"at": 1797600000, "grams": 80, "line": "PETG Matte", "color": "White", "hex": ["#FFFFFF"],
     "spool": "6576f341", "print": "a1b2", "name": "Roller", "project": "Toothpaste roller",
     "failed": false, "cost": 1.6}
  ],
  "wins": [{"at": 1797600000, "spool": "6576f341", "print": "a1b2", "name": "Roller"}]
}
```

- `since`: the earliest thing counted, or null.
- `cost`: only for the owner with costs on; null where there's no price.
- **Guests**: with `hide_usage` on, 403, and nothing is read. Otherwise no `cost`; `name` and `project` are empty for a
  print of a secret project, one whose file is unknown, or one whose project can't be read.

## GET /api/state (additions)

- Each AMS slot: `feeding` (bool), the one being printed from right now.
- `settings.edge_g` (guests too), `settings.hide_usage`.
- Each spool: `finished`, `empty`, `in_print` (bool: the running print uses it, also between its turns), `need` (grams the running print still needs, or null).

## POST (owner only)

| Path | Body | Does |
|---|---|---|
| `/api/spool/finish` | `{id}` | state `finished`, date today. Replies `{"more": n, "coming": n}` |
| `/api/spool/reopen` | `{id}` | state `open`, clears `finished` and `empty` |
| `/api/spool` | `{id, left}` | existing; a weight above 0 also clears `empty` |
| `/api/use` | `{id, grams}` | existing; also appends a hand entry |
| `/api/settings` | `{edge_g}` or `{hide_usage}` | existing route, new fields |

Nothing here sends anything to the printer or to Bambu.
