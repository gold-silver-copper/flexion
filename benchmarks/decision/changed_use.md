# Wave 3 · Changed customer application after the freeze (R2 — Application D)

All Wave 1–2 kernels, cost tables, interfaces, grading code, and production crates are **frozen** prior to Wave 3 execution and hash-verified in `.github/workflows/decision-changed-use.yml`:

- `crates`: `f584cbe03d7b4456dca4b7a10ce162fa5c9110f1`
- `languages`: `d6485b4d06095dbd950d079338a6947fa098ed70`
- `benchmarks/observation/owner.py`: `75f01dbee969459dc723f5e2011cc476cd7334dc`
- `benchmarks/decision/contracts.py`: `10589d4166195f3a69394458bf1d2b11fc136260`
- `benchmarks/decision/consequence.py`: `11de22260e6bf6ccda5caf7a96e284679f1f268e`
- `benchmarks/decision/joint_robust.py`: `83deff931b1ac2f34cf21dfb830a81b8c714dd4d`
- `benchmarks/decision/grade.py`: `af93877e66bd47f309fd8bef5d42515ece96ba6e`

## Independent fresh customer brief (`07731102`, Claude Opus 5.5)

Commissioned before Wave 2 dev results were observed and blind to all Wave 2 implementations (`consequence.py`, `joint_robust.py`, `competition.py`, `grade.py`). *(Disclosure: the customer's first `files read` of `decision/README.md` spilled past line 50 into the Wave 1B math summary; none of it entered the spec, noted honestly for discounting.)*

**Application D (Two-Mode Lexicon Desk):**
1. **Runtime mode switch (`Review` $\leftrightarrow$ `Publish`)** over ONE unchanged evidence history with zero refit, retraining, or grammar reload (S1).
2. **New Publish legal actions:** `publish_flagged` (ranked $\le 2$ entries with provenance; top right `1`, 2nd right `2`, neither `9`), `escalate_gap` (`1` if `GAP ∈ truth` else `3`), `escalate_identity` (`1` if `citation ∈ truth` else `3`), `abstain` (`2`). While `unresolved = true`, single-form publishing is illegal.
3. **Newly billable distinctions previously collapsed:**
   - **Gap vs identity:** `Gap { Table | Isolated }` produced ONLY from `None` of `table_cells_top1`/`best_candidate` (never `Grammar::best`, which falls back to lemma; publishing `Form(lemma)` on a GAP-only cell costs **15**!).
   - **Prediction vs attestation:** `Attested { surface, owner, multiplicity }` never masquerades as `Predicted { rank, score, HeldOutCalibrated | Ordinal }`.
   - **Score semantics:** `Known::default()` $\implies$ `HeldOutCalibrated`; non-empty `Known` $\implies$ `Ordinal` ONLY (never rendered with `%`, never thresholded as a probability).
   - **Ownership lifecycle & hostile edits:** `owner.Session` unresolved fan-out, resolve/retract byte-equal to fresh session, hostile edits rejected with state/digest unchanged, optional-mark preservation (`елка`/`ёлка`), cross-grammar & out-of-range cell rejection.
   - **Typed vs erased parity:** `Grammar::table_cells_top1` == `&dyn Inflect::table_cells_top1` across all 12 shipped languages and 75 POS.

## Architecture accounting & boundary findings (`5d537173`, GPT-6.3 Astra)

Without editing any frozen kernel, implementing Application D requires **two caller-side architecture layers** (explicitly counted as architecture, not free wrappers):
1. **External provenance & cell-preflight ledger** (`desk.py`): tracks `(grammar_id, cell_index)` bounds (because `&dyn Inflect` returns `[]`/`None` for out-of-range cells identically to a real gap!), preserves raw user surface alongside `Analyze::key` mark-folded keys, and records arrival order/ownership (because `Session.view()` sorts spellings and drops owner identity & arrival chronology).
2. **Second decision interpreter for Publish mode**: frozen `contracts.py` / `consequence.py` (`conseq_3d` 4-class RBNC) can reprice `publish_flagged` and B$\to$C stakes without retraining, **but cannot generally decide `escalate_gap`, `escalate_identity`, or the `15` lemma-on-GAP penalty** because `{GAP}`, `{citation}`, and `{third_form}` all collapse to `N = (0, 0, 1, 0)`. Frozen `CoherentModel` (`noisy.Model`) likewise excludes empty/GAP forms (`if all(forms)` in `noisy.py:163`).

Every capability K1–K15 is graded strictly from executed hosted observations in `desk.py` alongside a full refresh of the 12-language × 75-POS outside-consumer matrix (`benchmarks/lab/matrix.py`).
