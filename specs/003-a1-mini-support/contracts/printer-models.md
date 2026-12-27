# Contract: model descriptions

Extends [002's contract](../../002-a1-support/contracts/printer-models.md).

- Every model has `hotends` and `bed` on both sides, checked equal by `tests/test_models.py`.
- A name is matched to a model whole: "A1" is not found in "A1 mini", spaced or not.
- "A1 series" means both.
- The HTTP API is unchanged apart from `A1 mini` as a `model` value.
