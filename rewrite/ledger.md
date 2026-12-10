# Capability ledger (step 0 of `prompts/rewrite.md`)

Every capability a rearchitecture must keep, as one checkable sentence each, with the test that
pins it on `main` (8e27e62 plus the tests this branch adds). A cut is not done while a clause it
touches fails or loses its test. `UNPINNED` means no test decides the clause today; groups A and B
have none left, groups C and D keep theirs, with the reason.

How to read a pin:

- `flexion::grammar::tests::name` is a unit test (`cargo test -p flexion --lib name`).
- `end_to_end::name` is the integration test `crates/flexion-configs/tests/end_to_end.rs`
  (`cargo test -p flexion-configs --test end_to_end name`). It learns every language from the
  fixtures in `crates/flexion-configs/tests/fixtures`. Its `print_and_compare` writes the learned
  grammar as a crate, then compiles and tests that crate.
- `doctest german:README` is a README example of a shipped crate, written in
  `crates/flexion-configs/readme/<lang>.md` (or `extra/<lang>.rs`). It runs as a doctest of
  `languages/<lang>` (`cargo test --doc -p german`), so only the full gate runs it. A rebuild
  rewrites the crate but keeps the example.
- **new** marks a test this branch adds. All of them pass on `main` unchanged.

---

## A. What a caller of a language crate can do

A1. A free function per cell group (`german::noun(lemma, Case, Number)`, `latin::indicative(…)`)
returns the likeliest form as a `String`.
Pinned: doctests german:README (crates/flexion-configs/readme/german.md:6), russian:README
(readme/russian.md:6), latin:README (readme/latin.md:6), and those of the nine other crates
(readme/*.md, first `rust` block).

A2. A part of speech has a typed `Cell` enum. `From<(Case, Number)>` gives a cell, and
`Cell::index` numbers each group's values in order, the last fastest, from the group's offset.
Pinned: `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from`
(end_to_end.rs:320; the generated `index()` loop); doctest russian:README (readme/russian.md:20,
`form((Case::Genitive, Number::Singular))`).

A3. `Noun::new(lemma).form(cell)` is the first of `Noun::new(lemma).candidates(cell)`, and the
lemma itself when the grammar has no reading of it.
Pinned: doctest russian:README (readme/russian.md:20); `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why`
(grammar.rs:4361, **new**: `best` of a grammar with no reading is the lemma).

A4. `candidates(cell)` lists forms likeliest first. Each probability is in (0, 1], and a list sums
to at most 1 (+0.001).
Pinned: `end_to_end::every_word_has_every_form_with_a_probability_and_a_reason` (end_to_end.rs:205).

A5. Every candidate gives a reason: status `Listed`, or a paradigm name.
Pinned: `end_to_end::every_word_has_every_form_with_a_probability_and_a_reason` (end_to_end.rs:205).

A6. A candidate chosen by a rule carries `Evidence { ending, count, total }`: of `total` words in
`-ending`, `count` follow its paradigm. A listed one carries none.
Pinned: `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why` (grammar.rs:4361, **new**).

A7. A candidate prints as `form (P%, status): like paradigm; count of total words in -ending;
stem s-`, leaving out the parts it lacks (`dogz (100%, listed)`).
Pinned: `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why` (grammar.rs:4361, **new**).

A8. A form built on a stem the word lists names the stem (`Candidate::stem`), and its `paradigm` is
the ending table's name.
Pinned: `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why` (grammar.rs:4361, **new**).

A9. A listed cell's other spellings come in `Candidate::also`, in the dictionary's order (Italian
`il|lo|l'`).
Pinned: `end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not`
(end_to_end.rs:95; closed classes); `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why`
(grammar.rs:4361, **new**).

A10. `.given(cell, form)` drops the readings that cannot build that form, and the remaining forms
follow from it (Polish `blorp` given `blorpu` → `blorpie`).
Pinned: doctest polish:README (readme/polish.md:17);
`flexion::grammar::tests::rightmost_two_piece_paradigm_wins_unless_listed_or_excluded_by_known_form`
(grammar.rs:3534).

A11. A word's own principal parts, given, change none of its dictionary forms.
Pinned: `end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not`
(end_to_end.rs:95).

A12. `.gender(g)` (any inherent feature) keeps a paradigm whose words have another value at 1/20
of its weight. The paradigm stays a reading.
Pinned: `flexion::grammar::tests::what_the_caller_knows_weighs_readings_and_picks_a_derived_cell_s_source`
(grammar.rs:4296, **new**); doctest sanskrit:README (readme/sanskrit.md:6, `सुकुल` neuter).

A13. `.animacy(a)` (the feature relations depend on) picks the cell a derived cell copies (Russian
accusative = genitive if animate, nominative if inanimate). Unset, both forms are candidates,
weighted by the feature's rules.
Pinned: doctest russian:README (readme/russian.md:20);
`flexion::grammar::tests::what_the_caller_knows_weighs_readings_and_picks_a_derived_cell_s_source`
(grammar.rs:4296, **new**).

A14. `.spelled_in_full()` takes the lemma as written, with no marks restored (`thēsaurus`).
Pinned: doctest latin:README (readme/latin.md:29);
`flexion::grammar::tests::stress_cue_guides_readings_and_candidates_and_aligns_with_mark_restoration`
(grammar.rs:3424).

A15. `.declension()` (readings) lists paradigms with probability, status and the deciding rule.
For a word the dictionary lacks, the first is decided by a rule, and with nothing given they sum
to 1 (±0.01).
Pinned: `end_to_end::a_word_the_dictionary_lacks_takes_its_paradigm_with_evidence` (end_to_end.rs:250).

A16. Every word, listed or not, gets a non-empty candidate list in every cell, including cells
the dictionary leaves empty.
Pinned: `end_to_end::every_word_has_every_form_with_a_probability_and_a_reason` (end_to_end.rs:205).

A17. A word outside the words learned from still gets its dictionary forms (Finnish, learned from
four nouns).
Pinned: `end_to_end::a_word_beyond_the_words_learned_from_still_gives_its_dictionary_forms`
(end_to_end.rs:175); doctests english:README (readme/english.md:17, `glorp`), russian:README
(readme/russian.md:20, `бокр`).

A18. Each module's `pub static GRAMMAR` answers every word's every cell (forms and f32
probabilities, with and without inherent values and a given form) exactly as the learned grammar
does.
Pinned: `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from` (end_to_end.rs:320).

A19. `GRAMMAR` is inspectable data: its `cells`, and its `paradigms` as learned, can be read from
outside the crate.
Pinned: `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from` (end_to_end.rs:320,
**new** generated checks of `GRAMMAR.cells` and `GRAMMAR.paradigms.len()`).

A20. `GRAMMAR.table(lemma, known)` gives every cell's list, each equal to `candidates` of that
cell.
Pinned: `flexion::tests::inflect_answers_as_the_grammar_does` (lib.rs:449);
`flexion::grammar::tests::listed_stem_homographs_project_through_prosody` (grammar.rs:2642).

A21. `GRAMMAR.analyze(&GRAMMAR.index(), form, limit)` reads a form back into readings (lemma,
paradigm or listed, cells, probability, evidence) plus a `rest`. With anything read, they sum
to 1.
Pinned: `flexion::analysis::tests::readings_are_a_distribution_the_same_each_time_whatever_is_typed`
(analysis.rs:931); `end_to_end::a_form_reads_back_as_the_words_that_give_it` (end_to_end.rs:856).

A22. Feature enums have `ALL`, `short()`, `Display` (the long name) and `FromStr`, which reads
both names back. Any other name is an `UnknownValue` naming the feature.
Pinned: `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from`
(end_to_end.rs:320, **new** generated round-trip checks over every cell feature of five
languages); `flexion_train::print::printer_helpers_preserve_names_labels_and_invariants`
(print.rs:2233, the printed text).

A23. `&dyn Inflect` and `&dyn Analyze` answer as the grammar does, whatever its label types.
A cell past the last gives no candidates.
Pinned: `flexion::tests::inflect_answers_as_the_grammar_does` (lib.rs:449);
`flexion::analysis::tests::every_form_built_reads_back_as_its_word_and_cell` (analysis.rs:873, via
the `analyze` helper).

A24. The hand-written extras (German personal and reflexive pronouns, English `conjugate`,
`count_with_number`, French `before_vowel`, Italian `before_noun`) give their tables' forms.
Pinned: doctests german extra (crates/flexion-configs/extra/german.rs:12), english:README
(readme/english.md:27), french:README (readme/french.md:6), italian:README (readme/italian.md:6).

A25. A separable verb's main-clause, subordinate and participle forms place the particle
(`fing an`, `anfängt`, `angefangen`), and an inseparable one keeps it (`verfangen`).
Pinned: doctest german:README (readme/german.md:20).

A26. A multi-word lemma inflects (`pyytää anteeksi` → `pyydän anteeksi`), and an analytic cell is
the phrase it is (`ei ole tullut`, `amātus sum`, `gele gele`).
Pinned: doctests finnish:README (readme/finnish.md:11), turkish:README (readme/turkish.md:12);
`end_to_end::the_perfect_passive_is_the_participle_and_sum` (end_to_end.rs:644).

## B. What the runtime handles

B1. `table_cells_top1` gives each cell's first form exactly as `table_cells` does, over every
weighting of readings (ties included), prefixes, compounds, heads, given forms and `full`.
Pinned: `flexion::grammar::tests::top1_gives_each_cell_s_first_form` (grammar.rs:2840),
`…::top1_builds_every_reading_where_slots_are_unsorted` (2978),
`…::top1_retries_in_full_a_long_chain_a_skipped_reading_builds_cold` (3009),
`…::top1_builds_every_reading_of_a_form_too_unlikely_to_round_safely` (3071),
`…::a_first_form_of_none_is_not_dominated` (3114).

B2. The top-1 shortcut skips other readings only where it cannot change the first form. Under
trust below one, or with a word spelled several ways, every reading is built.
Pinned: `flexion::grammar::tests::top1_gives_each_cell_s_first_form` (grammar.rs:2840).

B3. A projection `table_cells(cells)` equals those rows of `table`, with repeats repeated and
out-of-range cells empty. It survives a cycle gap, a long cold chain, and an empty request on a
huge table.
Pinned: `flexion::grammar::tests::projection_preserves_a_cycle_gap_and_internal_sources` (2801),
`…::projection_falls_back_for_a_long_cold_chain` (3133), `…::an_empty_projection_of_a_huge_table_is_empty`
(3125), `…::listed_stem_homographs_project_through_prosody` (2642).

B4. A listed word's listed cells are the answer: probability 1, status `Listed`, other spellings
in `also`.
Pinned: `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why` (grammar.rs:4361, **new**);
`end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not` (95).

B5. A listed stem builds its slot's cells with the stem's ending table, and a form gives its stem
back (the augment's letter kept as the lemma's).
Pinned: `flexion::stems::tests::a_paradigms_slot_is_a_stem_and_an_ending_table` (stems.rs:221),
`flexion::stems::tests::a_paradigm_states_a_slot_with_a_stem_and_a_table` (stems.rs:266).

B6. A listed word's unlisted cells are told from its listed cells through the relations (the
accusative copies the listed genitive `людей`).
Pinned: `flexion::analysis::tests::a_word_listed_under_its_paradigm_or_by_a_copied_form_is_read_whatever_the_limit`
(analysis.rs:976).

B7. A word listed under two paradigms (or two accent classes) keeps both readings. A homograph's
forms are separate analyses.
Pinned: `flexion::grammar::tests::top1_gives_each_cell_s_first_form` (`dog` listed twice, 2840),
`…::listed_stem_homographs_project_through_prosody` (2642),
`flexion::analysis::tests::syncretic_cells_are_one_reading_and_homographs_and_listings_are_others`
(analysis.rs:899).

B8. A given principal part fixes the stem of its slot, and that slot's other cells are built on it.
Pinned: `end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not`
(end_to_end.rs:95).

B9. A word typed without marks is read in up to three spellings (a beam over its letters). Each
spelling's weight counts once over all readings, and listed forms win however it is spelled.
Pinned: `flexion::grammar::tests::compound_head_joining_strips_recursive_capital_and_honors_case_pairs`
(3627, `relog`/`log-goes` sums), `…::top1_gives_each_cell_s_first_form` (2840, marks).

B10. A spelling the dictionary lists for a key (`fox` → `fōx`) is used whether the word is typed
bare or in full.
Pinned: `flexion::grammar::tests::a_word_typed_without_its_marks_takes_its_listed_spelling_or_its_root_s`
(grammar.rs:4447, **new**).

B11. A root the training words agree on (`Marks::roots`) writes its letter ahead of the rules'
spelling, at 0.97. The rules' spelling stays a candidate, and the root is ignored when the word is
typed in full.
Pinned: `flexion::grammar::tests::a_word_typed_without_its_marks_takes_its_listed_spelling_or_its_root_s`
(grammar.rs:4447, **new**).

B12. Mark restoration is predicted by rules on the letters around a vowel and the part of speech
(`-genus` vs `-gēnus`). Typed in full, nothing is restored.
Pinned: `flexion::grammar::tests::stress_cue_guides_readings_and_candidates_and_aligns_with_mark_restoration`
(3424); `flexion_learn::marks::tests::a_mark_the_letters_leave_open_is_told_by_the_part_of_speech`
(marks.rs:364).

B13. A compound inflects only its last part, each part, or its first part (rest kept), as its
first part's rule says. A first part no rule reads is kept as written.
Pinned: `flexion::grammar::tests::a_compound_s_first_part_no_rule_reads_is_kept_as_written` (3786),
`…::compound_head_joining_strips_recursive_capital_and_honors_case_pairs` (3627).

B14. A kept rest goes after the inflected first part, or before it where the cell says (`kiinni
ottava`).
Pinned: `flexion::grammar::tests::a_kept_rest_goes_where_the_cell_puts_it_and_an_excluded_head_is_none`
(grammar.rs:4495, **new**).

B15. Separable prefixes go where the cell puts them (`lache ab`). Inseparable ones stay in front
and drop what the cell says (`Relowers`). Prefix readings share one probability with the unsplit
word, and a form two readings write is one candidate.
Pinned: `flexion::grammar::tests::a_compound_s_first_part_no_rule_reads_is_kept_as_written` (3786),
`…::compound_head_joining_strips_recursive_capital_and_honors_case_pairs` (3627).

B16. A word ending in a listed head inflects as that head behind its front (`Fahrschein` as
`Schein`), unless `Heads::not` names the head.
Pinned: `flexion::grammar::tests::compound_head_joining_strips_recursive_capital_and_honors_case_pairs`
(3627), `…::a_kept_rest_goes_where_the_cell_puts_it_and_an_excluded_head_is_none` (4495, **new**: `not`).

B17. A word typed with its own accent before a listed head keeps its own reading
(`Τιμόθεος` not as `θεός`). Matching a head's accent compares the syllable and the accent's kind.
Pinned: `end_to_end::a_word_typed_with_its_accent_before_its_head_keeps_it` (829);
`flexion::grammar::tests::accent_class_selection_matches_first_vowel_stress_on_diphthong` (4040).

B18. A word written in parts with no compound rule inflects each part as written (`так так`).
Pinned: `flexion::grammar::tests::a_word_no_paradigm_fits_is_guessed_but_its_lemma_cell_is_the_word`
(3170).

B19. A phrase keeps each word's own accent, and no rule places one on the phrase.
Pinned: `flexion::stress::tests::a_phrase_keeps_each_word_s_accent` (stress.rs:546).

B20. Accent is placed per cell (stem, ending, recessive). The law of limitation moves it and picks
acute or circumflex by syllable length, `-εως` counts short, and diphthongs are one syllable.
Pinned: `flexion::stress::tests::the_law_of_limitation` (stress.rs:566),
`flexion::stress::tests::the_genitive_in_εως_keeps_the_accent_on_the_third_syllable_from_the_end`
(stress.rs:494).

B21. A typed accent picks the accent class (and paradigm, through a stress cue), including
first-vowel stress on a diphthong. Unaccented input falls back to the prior.
Pinned: `flexion::grammar::tests::stress_cue_guides_readings_and_candidates_and_aligns_with_mark_restoration`
(3424), `…::accent_class_selection_matches_first_vowel_stress_on_diphthong` (4040).

B22. A capital keeps its accent, and a word reads the same however its marks are composed (NFC or
NFD).
Pinned: `flexion::stress::tests::a_capital_keeps_its_accent` (stress.rs:519),
`flexion::stress::tests::a_word_reads_the_same_however_composed` (stress.rs:534).

B23. Every built form goes through the sound laws at its seam (`рук+ы` → `руки`). A law applies
at the seam without parsing the tail.
Pinned: `flexion::stems::tests::join_runs_laws_at_the_seam_without_parsing_the_tail` (stems.rs:210);
`flexion::analysis::tests::every_form_built_reads_back_as_its_word_and_cell` (analysis.rs:873).

B24. The sound-law notation is one engine. It has simultaneous rules applied in order, captures,
classes, environments and exclusions, directions, anchors, tiers and harmony. It agrees with
Brassica on the shared subset, and a compiled static program equals the runtime-compiled one.
Pinned: `sound_laws` tests (crates/sound-law/tests/sound_laws.rs:20–546, 29 tests),
`conformance::shared_subset_cases` (conformance.rs:294),
`brassica_latin_portuguese::complete_latin_to_portuguese_example` (56),
`static_program::a_static_program_is_the_compiled_one` (static_program.rs:96),
`sound_law_macros::tests::reads_what_the_printer_writes_and_nothing_else` (sound-law-macros/src/lib.rs:395).

B25. A cell few or no words have gets a form by analogy with another pair of cells, with status
`Unattested`.
Pinned: `flexion::grammar::tests::a_candidate_says_how_likely_it_is_and_why` (grammar.rs:4361, **new**);
`end_to_end::every_word_has_every_form_with_a_probability_and_a_reason` (205).

B26. A relation picks its source cell by the word's feature when told, else weights the sources
by the feature's rules. It changes the source's ending by rules on that ending (Latin `-ī →
-istī`, `-iī → -īstī`) and can be read backwards.
Pinned: `flexion::grammar::tests::what_the_caller_knows_weighs_readings_and_picks_a_derived_cell_s_source`
(4296, **new**); `flexion::paradigm::tests::a_source_is_a_form_the_relation_makes_the_given_one_of`
(paradigm.rs:684); doctest `flexion` `relation!` (crates/flexion/src/lib.rs, `macro_rules! relation`).

B27. Capitalisation: a grammar that capitalises writes Title case, typed capitals inside a word
are copied letter by letter (`iPhones`, `FreiHäuser`), and a word typed all in capitals is cased as
the grammar cases it (`Hunde`). Turkish `İ/i`, `I/ı` round-trip.
Pinned: `flexion::grammar::tests::a_word_s_capitals_are_copied_letter_by_letter` (3835),
`…::a_head_s_forms_that_recase_alike_are_one_candidate` (3882),
`…::unfolded_uppercase_lemma_keeps_lowercase_suffix` (3378),
`flexion::orthography::tests::turkish_case_pairs_roundtrip_both_i_letters_nfc_and_nfd` (orthography.rs:700).

B28. A word no paradigm's lemma fits gets the commonest one-stem paradigm's forms, status
`Unsettled`, and its lemma cell is the word as typed (cased as the grammar writes words).
Pinned: `flexion::grammar::tests::a_word_no_paradigm_fits_is_guessed_but_its_lemma_cell_is_the_word`
(3170), `…::fitless_matches_base_marks_and_prefers_single_stem_paradigm` (3237).

B29. A lemma that fits only when combining marks are ignored (`sonreír` on `~ir`) is read that
way. Distinct Hangul syllables are not confused.
Pinned: `flexion::grammar::tests::fitless_matches_base_marks_and_prefers_single_stem_paradigm` (3237).

B30. Among two-piece paradigms of one tail, the one whose stem split is rightmost wins, unless the
word is listed or a given form rules it out.
Pinned: `flexion::grammar::tests::rightmost_two_piece_paradigm_wins_unless_listed_or_excluded_by_known_form`
(3534), `flexion::paradigm::tests::paradigm_two_piece_tail_group_and_min_span` (paradigm.rs:854).

B31. A choice is decided by the longest matching rule (smoothed by the broader ones), and a listed
word by its listing. Only values the word can take are given. A rule's status is `Regular` when
Yang's tolerance holds.
Pinned: `flexion::choice::tests::the_most_specific_rule_decides` (choice.rs:744),
`flexion::choice::tests::tolerance_follows_yang` (766), `flexion::choice::tests::read_blended_matches_read_exactly` (775).

B32. Auxiliary cues (start, CV shape, stress, phrase) combine with the rules without counting a
subsumed rule twice.
Pinned: `flexion::choice::tests::cues_combine_without_double_counting_subsumed_rules` (choice.rs:823).

B33. Patterns bind and fill stems: a fleeting vowel (`~о~`), circumfixes (`ge~t`), reduplication
(`%ε~κα`, `%~`), alternating stems (`~ˇ`), seam markers for laws, and binding by folded letters.
Pinned: `flexion::pattern::tests::binds_and_fills` (pattern.rs:270).

B34. Orthography reads and writes stress and case (`ё` stressed by itself, one syllable unmarked),
and looks words up by a folded key (`ёжик` = `ежик`). A Greek circumflex closing a diphthong is
not vowel length.
Pinned: `flexion::orthography::tests::reads_and_writes_stress` (orthography.rs:568),
`…::every_cased_letter_is_read_lowercase` (588),
`…::lowercase_str_preserves_greek_length_final_sigma_and_initial_breathings` (739),
`…::a_mark_reading_drops_never_takes_its_letter_s_place` (655),
`…::a_breathing_behind_a_consonant_of_the_word_is_dropped` (676),
`end_to_end::a_circumflex_closing_a_diphthong_is_not_vowel_length` (587).

B35. A recension (Old Church Slavonic titla) round-trips and expands every reading, and a
multi-letter pre-fold is read before stress is placed.
Pinned: `flexion::orthography::tests::a_recension_round_trips_and_expands_every_reading` (634),
`…::a_pre_fold_of_several_letters_is_read_before_stress_is_placed` (614),
`slavic_configs::the_synodal_recension_round_trips_and_reads_its_marks_and_titla` (slavic_configs.rs:152).

B36. Analysis: every built form reads back as its word and cell, syncretic cells are one reading,
listings are read whatever the limit, a typed accent reads back only where the form has it, and the
cache is bounded and keeps evidence.
Pinned: `flexion::analysis::tests::every_form_built_reads_back_as_its_word_and_cell` (873),
`…::syncretic_cells_are_one_reading_and_homographs_and_listings_are_others` (899),
`…::a_typed_accent_reads_back_only_where_the_form_has_it` (995),
`…::index_caps_cell_allocation_and_handles_out_of_range_relation_sources` (1032),
`…::index_cache_bounds_entries_and_preserves_evidence` (1116).

B37. `without_exceptions` clears every per-word table (listings, exceptions, spellings, listed
prefixes) and keeps every rule and root.
Pinned: `flexion::grammar::tests::without_exceptions_clears_every_lexical_table_and_preserves_rules` (3925).

B38. Answers are deterministic: the same call gives the same list each time.
Pinned: `flexion::analysis::tests::readings_are_a_distribution_the_same_each_time_whatever_is_typed`
(931); `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from` (320, exact f32
equality between two builds of the same grammar).

## C. What the trainer and tools do

C1. `extract` writes a header naming the code and config it was made from. A build refuses an
extract made by other code or another config, or a stale one, and every config file is in that
header.
Pinned: `flexion_train::extract::tests::an_extract_made_by_other_code_or_config_is_refused`
(extract.rs:918), `…::a_build_key_refuses_a_stale_extract` (971),
`xtask::tests::every_config_file_is_in_the_extract_header` (main.rs:2970).

C2. Extraction keeps the dictionary's length marks and breathings (`ᾰ̓κούω`), drops an inflected
form's page that only repeats its lemma's table (`γέγονε`), keeps one with its own table
(`βελτίων`), and expands a recipe cell into its phrases (`fātus sum`).
Pinned: `end_to_end::the_augment_is_one_law_whatever_vowel_it_meets` (785),
`end_to_end::an_inflected_form_with_its_own_table_is_no_word` (267),
`end_to_end::the_perfect_passive_is_the_participle_and_sum` (644).

C3. Extraction records each lexeme's provenance (source edition, order, senses, form-of /
alt-of), and the Russian edition merges into the English one.
UNPINNED: the fixtures exercise `add_edition` (end_to_end.rs `data`) but no assertion reads the
recorded `of` or `source`. Cut 1 rebuilds exactly this, so its spike must add the test.

C4. A learned grammar gives every dictionary form of every fixture word in every language, with
and without its principal parts.
Pinned: `end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not` (95).

C5. The learner finds sound laws at the seam and inside alternating stems, merges laws that
differ only in the stem letter, finds harmony as one law on a tier (the Greek augment as one law
for every vowel), and every relation's changes have a reader.
Pinned: `flexion_learn::laws::tests::finds_the_change_at_the_stem_edge` (laws.rs:4616),
`…::learns_a_change_inside_alternating_stems` (4724),
`…::laws_that_differ_only_in_the_stem_letter_are_one_law` (4811),
`…::found_laws_and_twins_read_off_them_do_what_the_program_does` (4912),
`end_to_end::harmony_is_one_law_and_endings_name_its_class_letters` (283),
`end_to_end::the_augment_is_one_law_whatever_vowel_it_meets` (785),
`end_to_end::every_relation_s_changes_have_a_reader` (602).

C6. The learner's speedups equal the slow path: batched law trials equal one at a time, a
quick trial equals the full one, and the prepared fit equals brute force.
Pinned: `flexion_learn::laws::tests::laws_tried_a_batch_at_a_time_are_those_tried_one_at_a_time`
(4998), `…::a_law_tried_quickly_is_the_law_tried_in_full` (5047),
`flexion_learn::learn::tests::prepared_fit_matches_brute_force` (learn.rs:5538).

C7. Choice learning keeps rules and lists the rest, and discovers CV and prefix cues. Compound,
prefix and head learning: `flexion_learn::learn::tests` 5057–5307. Phrases:
`flexion_learn::phrase::tests` (phrase.rs:426–554). Stem slots:
`flexion_learn::stems::tests::slots_split_where_stems_alternate_in_many_words` (stems.rs:1012).
Marks roots: `flexion_learn::marks::tests::a_root_is_told_by_every_form_of_its_words_once_each` (392).
Pinned: `flexion_learn::choose::tests::learns_rules_and_lists_the_rest` (choose.rs:756),
`…::learn_cued_discovers_cv_and_prefix_cues` (783), and those named.

C8. Held-out words never reach the tiers the learner fits.
Pinned in part: `flexion_learn::laws::tests::tiers_ignores_held_out_words` (laws.rs:5223).
UNPINNED for the rest: splits are made in several places (`prompts/rewrite.md`, cut 1), and no
test checks that every one of them excludes held-out words. Cut 1 is meant to make this a type.

C9. A printed crate answers as the grammar it was printed from, and its code compiles under
`-D warnings`.
Pinned: `end_to_end::a_printed_grammar_answers_as_the_grammar_it_was_printed_from` (320).

C10. The same entries print byte-identical crates whatever order the hash maps take, and
`with_seed` is scoped.
Pinned: `end_to_end::the_same_entries_print_the_same_crate_whatever_order_the_hash_maps_take` (527),
`flexion_learn::tests::with_seed_is_scoped_and_never_corrupts_live_maps` (flexion-learn/src/lib.rs:182),
`flexion_learn::par::tests::every_item_comes_back_in_its_place` (par.rs:160).

C11. A saved build loads and prints the same crate. Writing it again touches no file, a file it no
longer has goes, and every source file is in the build key (or only formats).
Pinned: `end_to_end::a_saved_build_prints_the_crate_its_learning_printed_and_rewrites_nothing` (703),
`flexion_train::saved::tests::every_source_file_is_in_the_key_or_only_formats` (saved.rs:240).

C12. The printer writes through no symlink, and pruning removes a stale link but not its target.
Pinned: `flexion_train::print::tests::pruning_removes_a_stale_link_but_not_what_it_points_to`
(print.rs:2396), `…::a_link_on_the_way_is_never_written_through` (2413).

C13. `build` asks the shipped grammar again for every one of its own entries ("reproduced"),
switches left-out words by the words asked, and workers leave the root README to their parent.
Pinned: `flexion_train::pipeline::tests::reproduced_asks_every_entry_of_the_dictionary_s_own`
(pipeline.rs:526), `…::left_out_switches_by_asked_words_and_keeps_their_order` (543),
`xtask::tests::build_workers_leave_the_root_readme_to_their_parent` (main.rs:2903).

C14. `readme` writes the root README's tables from the crate READMEs, joined by heading and
column.
Pinned: `xtask::summary::tests::tables_join_by_heading_and_columns_under_each_language`
(summary.rs:124), `…::the_root_readme_has_the_crate_readmes_numbers` (152).

C15. `try` scores a tenth other than the reported one (tenth 2; `--final` the reported tenth), and
`--train-share` samples the words learned from by the same hash.
Pinned in part: `xtask::tests::a_train_share_samples_the_words_learned_from_too` (main.rs:2853).
UNPINNED: which tenth `try` and `try --final` score. Cut 1 replaces the split, so its spike
decides this by type.

C16. Every flag is known, belongs to its commands and takes its value. `sweep` validates its
languages against the shipped set, and `sig23 --generic` is for one language.
Pinned: `xtask::tests::flags_are_known_and_each_takes_its_value` (main.rs:2643),
`xtask::tests::sweep_languages_validates_against_shipped_set` (2619),
`xtask::tests::sig23_generic_is_for_one_language_only` (2634).

C17. `inspect` shows one word's readings, forms and evidence under the scored or the shipped
grammar.
UNPINNED: a debugging command whose output is for people. A test would be a snapshot, which the
rules forbid.

C18. `audit` reports a language's cells by how the dictionary fills them. `bench`, `nonce` and
`compare` time the runtime, make nonce words, and diff two runs.
UNPINNED: no tests; xtask/src/audit.rs and bench.rs have none. Their output is for people.

C19. xtask writes only into the checkout it was built from, and the cache path versions every
language.
Pinned: `xtask::tests::xtask_writes_only_into_the_checkout_it_was_built_from` (main.rs:2925),
`xtask::tests::cache_path_versions_all_languages_and_tags_case_pair_overrides` (2990).

C20. `gate` rejects malformed and mixed flags, parses `time` output, and its RSS limit is
exclusive.
Pinned: `xtask::gate::tests::parse_args_rejects_malformed_and_mixed_flags` (gate.rs:289),
`xtask::gate::tests::time_output_parses_and_rss_limit_is_exclusive` (333).

C21. Configs validate, with contradictions, duplicates and layout mismatches rejected, and every
built language's config is valid.
Pinned: `flexion_configs::tests::validate_rejects_malformed_specs_contradictions_duplicates_and_layout_mismatches`
(flexion-configs/src/lib.rs:328), `…::part_parses_all_fields_source_modes_any_head_and_multiple_citations`
(276), `end_to_end::every_language_gives_its_dictionary_forms_with_its_principal_parts_given_or_not` (95).

C22. The Slavic configs outside the built twelve are valid and addressable, and each dump repair
puts a form in its own cell only.
Pinned: `slavic_configs::the_slavic_configs_are_valid_addressable_and_outside_the_built_languages`
(slavic_configs.rs:48), `…::the_six_dump_repairs_put_each_form_in_its_own_cell_only` (115),
`…::ukrainian_czech_and_bulgarian_tables_fill_their_own_cells_only` (279).

C23. Editor classes are read from Wiktionary's templates.
Pinned: `xtask::editors::tests::the_editors_classes_are_read_from_their_templates` (editors.rs:314).

C24. `sig23` scores a SIGMORPHON language with the shared learner. Every row counts and no answer
is wrong. A malformed row is an error naming its line, and a scored lemma that is a training
lemma is refused.
Pinned: `xtask::sig23::tests::every_row_counts_and_no_answer_is_wrong` (sig23.rs:2403),
`…::a_malformed_row_is_an_error_naming_its_line` (2418),
`…::a_scored_lemma_that_is_a_training_lemma_is_refused` (2448).

C25. The SIGMORPHON promotion gates (densify, edges, heads, analogy, transducer, combine) each
need every fold and a margin, and their splits are deterministic and disjoint.
Pinned: `xtask::sig23::densify::tests::promotion_needs_every_fold_and_no_loss` (densify.rs:392),
`xtask::sig23::edges::tests::promotion_needs_a_win_in_each_complete_fold` (edges.rs:207),
`xtask::sig23::analogy::tests::evidence_gate_requires_five_folds_relative_margin_and_two_to_one_lemma_precision`
(analogy.rs:627), `xtask::sig23::transducer::tests::evidence_gate_requires_five_non_losing_folds_margin_and_lemma_precision`
(transducer.rs:1311), `xtask::sig23::combine::tests::the_split_is_by_key_deterministic_and_disjoint_and_b_w_prime_see_only_kept`
(combine.rs:189), `xtask::sig23::tests::seeded_cv_gate_requires_all_folds_and_margin` (sig23.rs:2822).

C26. The Devanagari and Ethiopic codecs round-trip every code point and reject illegal sequences.
Pinned: `xtask::sig23::codec::tests::ethiopic_codec_roundtrips_every_codepoint_and_rejects_illegal_pairs`
(codec.rs:422), `…::devanagari_codec_roundtrips_and_rejects_illegal_sequences` (498),
`…::detect_uses_script_evidence_and_falls_back_on_sentinel_collision` (639).

C27. The SIGMORPHON manifest's total is the sum of its languages. An earlier manifest is gone
before scoring, a dirty tree is refused unless `--dirty`, and the tally counts no answer as wrong.
Pinned: `xtask::sig23::manifest::tests::manifest_total_is_the_sum_of_its_languages` (manifest.rs:307),
`…::an_earlier_manifest_is_gone_before_scoring` (362), `…::a_tree_with_changes_is_refused_unless_dirty`
(410), `…::tally_counts_right_answers_and_no_answer_as_wrong` (391),
`…::there_is_a_worker_and_at_most_one_per_language` (384), `…::only_the_generic_child_is_told_generic` (340).

## D. What the evaluation reports

D1. A held-out word is in a tenth by a hash of its spelling, the same in every run and for every
part of speech that learns from another's words.
Pinned: `xtask::tests::a_train_share_samples_the_words_learned_from_too` (main.rs:2853; `measure::kept`
by hash). UNPINNED for the tenth itself (`measure` has no test of the split): cut 1 replaces it.

D2. A form is right when it reads as the dictionary's: letters, marks and stress, not capitals or
folded spellings.
Pinned: `flexion_learn::eval::tests::a_form_is_scored_as_the_orthography_reads_it` (eval.rs:1170).

D3. The lemma's own cell is scored only where it is not what was typed.
Pinned: `end_to_end::the_lemma_s_own_form_is_scored_only_where_it_is_not_what_was_typed` (572).

D4. "Compatible with stated length" counts a form that differs only by a length mark its table
never states otherwise.
Pinned: `flexion_learn::eval::tests::a_length_mark_is_compatible_where_the_table_never_states_otherwise` (1249).

D5. Letters and accent are scored apart (letters right, then accent given the letters).
Pinned: `flexion_learn::eval::tests::score_letters_accuracy_and_accent_given_letters` (1280),
`xtask::outcomes::tests::outcomes_letters_column_backwards_compatible` (outcomes.rs:421).

D6. The homograph ceiling tells headwords apart only by what is typed, and finds a class decided by
gender only when the features are given.
Pinned: `flexion_learn::eval::tests::the_ceiling_tells_headwords_apart_by_what_is_typed` (1202),
`flexion_learn::ceiling::tests::a_class_its_gender_decides_is_found_only_with_the_features` (ceiling.rs:186).

D7. The floor is the SIGMORPHON 2017 baseline written again (suffix and prefix rules), on the same
words, within its cell budget.
Pinned: `flexion_learn::baseline::tests::learns_suffix_and_prefix_rules` (baseline.rs:210),
`…::words_past_the_cell_budget_are_not_aligned` (222).

D8. "Against the floor" and the significance of a gain are paired, word by word. A clear gain is
significant and no change is not.
Pinned: `flexion_learn::measure::tests::a_clear_gain_is_significant_and_no_change_is_not` (measure.rs:683).

D9. The coding cost charges a listed form more than its pattern.
Pinned: `flexion_learn::bits::tests::a_listed_form_costs_more_than_its_pattern` (bits.rs:61).

D10. Errors are classed (class, marks, accent, stem, ending, variant, homograph, gap). A mark is one
the spelling folds, and a word's stem is what half its forms begin with.
Pinned: `flexion_learn::measure::tests::a_mark_is_one_the_spelling_folds_not_any_combining_character`
(611), `…::a_word_s_stem_is_what_half_its_forms_begin_with` (565).

D11. "By block" averages over groups of cells that leave the lemma's stem together.
Pinned: `flexion_learn::measure::tests::cells_that_leave_the_lemma_s_stem_together_are_one_group` (633),
`…::the_same_grouping_agrees_fully_and_a_split_one_less` (673).

D12. "On a training word / new root" finds a held-out word that is a training word behind a prefix
or a compound's front.
Pinned: `flexion_learn::measure::tests::a_word_on_a_training_word_with_a_prefix_is_found` (705).

D13. "Reproduced N of N" asks every entry the shipped grammar was learned from, each homograph's.
Pinned: `flexion_train::pipeline::tests::reproduced_asks_every_entry_of_the_dictionary_s_own` (526).

D14. The scores table says what each number counts (words, forms, given 1/2/3 with their word
counts).
Pinned: `flexion_train::report::tests::the_scores_table_says_what_its_numbers_count` (report.rs:385).

D15. Columns with no test of their own: calibration error, top-3, among the candidates, every cell
right, the 95% interval by resampling words, features given, seen and unseen cells, any listed
form, own / form-of / alt-of, phrases, irregular lines, the shipped-vs-scored laws table, and lines
and bytes of grammar.
UNPINNED: they are computed in `flexion_learn::measure` and `flexion_train::report` with no test
per column. Cut 1's outcomes record is meant to make each a query over one record, testable there.

D16. SIGMORPHON counts: every row is counted and no answer counts as wrong (C24, C27).
Pinned: as C24 and C27.

---

## Known defects

None found: every clause written for groups A and B passes on `main` unchanged.

One observation from reading the code, which no clause covers and which I did not test. With an
inherent value given, readings of the other value are multiplied by 1/20 and not renormalised
(`select_inflections_with`, grammar.rs `OTHER_VALUES`). So `readings()` and a cell's candidates
then sum to less than one: in A12's fixture the candidate list holds about 0.1 + 0.045. That is
within A4 (at most one), but cut 2 should decide whether "the rest" is meant.

## Counts

A clause counts as newly pinned if, before this branch, no test decided all of it.

| group | clauses | pinned before this branch | newly pinned | pinned in part | unpinned |
|---|---:|---:|---:|---:|---:|
| A | 26 | 18 | 8: A3 (the lemma when no reading), A6, A7, A8, A12 (the 1/20), A13 (unset: both forms weighted), A19, A22 | 0 | 0 |
| B | 38 | 32 | 6: B10, B11, B14, B16 (`Heads::not`), B25 (`Unattested`), B26 (the source picked by the feature) | 0 | 0 |
| C | 27 | 22 | 0 | 2: C8, C15 | 3: C3, C17, C18 |
| D | 16 | 14 | 0 | 1: D1 | 1: D15 |
| all | 107 | 86 | 14 | 3 | 4 |

Tests added: four in `crates/flexion/src/grammar.rs` (lines 4296, 4361, 4447, 4495), and
generated checks inside `end_to_end::print_and_compare` (`GRAMMAR` fields, feature-enum
round-trips).
