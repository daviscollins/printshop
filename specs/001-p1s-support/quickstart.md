# Checking the feature

Never test against the real `data/`: use `./preview.sh` (`fresh` for a new install), the tests and
the demo.

## Automatic

```sh
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
cd web && npm run check && npm test && npm run build:demo
```

Tests cover: migration of an existing install; each row of the
[setup routes](contracts/http-api.md); no secret in any reply; upkeep and parts across
P2S → P1S → P2S; partial reports leaving loaded slots loaded; no P1S upkeep job oiling the X rods.

## By hand

| Scenario | Expected |
|---|---|
| Start on an empty data folder | Wizard offers itself; setup asked nothing about a printer |
| Skip it | No model's content shown |
| Pick P1S, no connection | P1S name, drawing, upkeep, stock plate and hotend |
| Pick P2S with a `01P` serial | Says it is a P1S; saves nothing under P2S |
| Start on a copy of today's data | Same spools, equipment, upkeep and history; no wizard |
| Open as a guest | No wizard, no connection details |
| Dev demo (`./dev-site.sh`), fresh start | Empty app and wizard; finish for each model; go back |
| Dev demo wizard, the hint's made-up values | Wrong code, printer off and mismatch each shown |

## With real hardware

Redo setup on the owner's P2S and check a print tracks as before. A P1S owner's confirmation is
what would let the docs drop "untried".
