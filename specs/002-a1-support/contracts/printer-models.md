# Contract: model descriptions

`app/printshop/models.py` and `web/src/lib/models.ts` describe the same ids, checked by
`tests/test_models.py`.

- Each model has `ams`: the AMS kinds it takes, in the order setup offers them. Both sides match.
- `AMS_UNITS` goes. Anything that asked it "is this an AMS?" uses every model's `ams` together.
- An upkeep job's `ams`, when given, holds only kinds that some model takes.
- Names are matched whole: `A1 mini` is not `A1`.
- The A1 reaches `dev` offered only with its connection and upkeep, and is not released without
  its drawings.
