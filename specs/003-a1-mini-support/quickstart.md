# Quickstart: checking the A1 mini

Nothing here touches the real printer or data.

## Checks
```sh
cd web && npm run check && npm test
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

## On the dev demo (`./dev-site.sh`)

1. Fresh start, pick A1 mini: tagged Beta, AMS lite offered first, the hub note shown.
2. The Equipment tab shows a mini with one upright, the lite beside it. Phone too.
3. Upkeep has a Z rail and one lead screw.
4. Add accessory: no SuperTack or Engineering plate.
5. Switch to A1 and back: hotends stay on; each gets its own size of plate.
6. Switch to P2S and back: the right plate, hotend and AMS return.

## Tests must cover
- `030` is a mini; an A1's parts and a mini's are not mixed up; "A1 series" fits both.
- Plate sizes: stock, restore, add by hand, import, and an old plate counting as 256 mm.
- The A1's and mini's starter kits, with and without a lite, and nothing doubled.
- P2S, P1S and A1 installations unchanged.
