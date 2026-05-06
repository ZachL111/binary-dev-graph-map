# binary-dev-graph-map

`binary-dev-graph-map` keeps a focused Rust implementation around developer tools. The project goal is to build a Rust toolkit that studies graph behavior through log and snapshot fixtures, with replay consistency checks and no network dependency.

## Why This Exists

I want this repository to be useful as a quick reading exercise: fixtures first, implementation second, verifier last.

## Binary Dev Graph Map Review Notes

The first comparison I would make is `review cost` against `diagnostic quality` because it shows where the rule is most opinionated.

## Capabilities

- `fixtures/domain_review.csv` adds cases for change width and diagnostic quality.
- `metadata/domain-review.json` records the same cases in structured form.
- `config/review-profile.json` captures the read order and the two review questions.
- `examples/binary-dev-graph-walkthrough.md` walks through the case spread.
- The Rust code includes a review path for `review cost` and `diagnostic quality`.
- `docs/field-notes.md` explains the strongest and weakest cases.

## Implementation Shape

The repository has two validation layers: the original compact policy fixture and the domain review fixture. They are separate so one can change without hiding failures in the other.

The Rust code keeps the review rule close to the tests.

## Local Usage

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify.ps1
```

## Verification

That command is also the regression path. It verifies the domain cases and catches mismatches between the CSV, metadata, and code.

## Roadmap

This remains a local project with deterministic fixtures. It does not depend on credentials, hosted services, or live data. Future work should add richer malformed inputs before widening the public API.
