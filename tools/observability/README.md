# Offline consumer equivalence checks

This is a standalone Cargo workspace, not a member of Flexion's workspace. It uses only the public runtime and the twelve generated crates through path dependencies. Run from the repository root on the build server with a populated Cargo cache:

```sh
set -eu
manifest=tools/observability/Cargo.toml
scratch=$(mktemp -d "${TMPDIR:-$PWD}/flexion-equivalence.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
CARGO_TARGET_DIR="$scratch/plain" cargo +1.88.0 test --offline \
  --manifest-path "$manifest" --test equivalence > "$scratch/plain.answers"
CARGO_TARGET_DIR="$scratch/research" cargo +1.88.0 test --offline \
  --manifest-path "$manifest" --test equivalence --features research > "$scratch/research.answers"
cmp "$scratch/plain.answers" "$scratch/research.answers"
```

The test target writes progress to stderr and one complete public answer per comparison case to stdout. The streams are temporary and compared only between builds of the same test, not with a golden file. Don't commit the generated lockfile or answer streams.

The test exercises every shipped part of speech (75 generated grammars), a supplied noun form in each language, Latin supplied/marked and Russian inherent-feature queries, and an owned grammar with dependent, conflicting and masked clues, a variant, and a gap. It compares ordered `Candidate`s across `Grammar` and `dyn Inflect`, including whole tables, individual cells, full/reversed/repeated/sparse/out-of-range projections and top-one projections. Large tables sample single cells but still compare every cell in both dense orders. Reverse checks use one public noun surface per language plus positive and empty owned controls, through `Grammar` and `dyn Analyze` at limits 0, 1 and unlimited, with fresh and populated `Index` caches. The owned reverse proposal is also checked forward.

The optional consumer feature forwards to `flexion/research`. In that binary, the same query runs unscoped, with `derivation::capture(4096, &[], query)`, and in count-only identity replay with `capture(0, &[], query)`. The latter means **no retained derivation nodes** with a count of omitted nodes, not per-kind aggregation or a promise of zero research allocations. No oracle or intervention is used. Returned values are compared in full, including scores, evidence, variants, status, and reverse omitted probability. The harness checks detail capture is active and checks node-count conservation across caps for forward queries.

This is a bounded public-fixture test, not a corpus evaluation or a cost benchmark. It does not fit a learner, exhaustively search headwords or reverse inventories, test nonempty interventions, or validate sidecars or the CLI.
