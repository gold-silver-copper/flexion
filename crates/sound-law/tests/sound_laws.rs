use sound_law::{Class, Map, Rule, RuleSet, sound_laws};

const RUTHENIAN_SEAM: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u", "y"];
        HUSHING = ["zz", "sz", "cz", "szcz"];
        VELAR_OR_HUSHING = ["k", "g", "h", "zz", "sz", "cz", "szcz"];
    }
    rules {
        // `|` marks the stem/ending seam that the old specialized interpreter
        // received as two separate function arguments.
        drop_glide: "|j" => "|" / "{HUSHING}" _ "{V}";
        y_after_velar_or_hushing: "|y" => "|i" / "{VELAR_OR_HUSHING}" _ "";
        collapse_jj: "|j" => "|" / "j" _ "";
        remove_seam: "|" => "";
    }
};

#[test]
fn subsumes_the_existing_contextual_rewrite_dsl() {
    let laws = RUTHENIAN_SEAM.compile().unwrap();
    assert_eq!(laws.apply("nozz|jy"), "nozzi");
    assert_eq!(laws.apply("czitaj|jesz"), "czitajesz");
    assert_eq!(laws.apply("noczj|ju"), "noczju");
}

#[test]
fn simple_rules_subsume_letter_maps() {
    const PALATALIZATION: RuleSet<'static> = sound_laws! {
        classes {}
        rules {
            k: "k" => "cz";
            g: "g" => "zz";
            h: "h" => "sz";
        }
    };

    assert_eq!(PALATALIZATION.apply("drug").unwrap(), "druzz");
    assert_eq!(PALATALIZATION.apply("ruka").unwrap(), "rucza");
}

#[test]
fn captures_can_be_reordered_duplicated_and_deleted() {
    const METATHESIS: RuleSet<'static> = sound_laws! {
        classes {
            V = ["a", "e", "i", "o", "u"];
            C = ["p", "t", "k", "s", "r"];
        }
        rules {
            swap: "{c:C}{v:V}" => "{v}{c}";
        }
    };
    assert_eq!(METATHESIS.apply("pat ku").unwrap(), "apt uk");

    const ASSIMILATION: RuleSet<'static> = sound_laws! {
        classes { C = ["p", "t", "k"]; }
        rules { regress: "{left:C}{right:C}" => "{right}{right}"; }
    };
    assert_eq!(ASSIMILATION.apply("apta").unwrap(), "atta");
}

#[test]
fn correspondence_maps_preserve_class_pairing() {
    const VOICING: RuleSet<'static> = sound_laws! {
        classes {
            VOICELESS = ["p", "t", "k"];
            V = ["a", "e"];
        }
        maps {
            VOICE = ["p" => "b", "t" => "d", "k" => "g"];
        }
        rules {
            intervocalic_voicing: "{stop:VOICELESS}" => "{stop|VOICE}" / "{V}" _ "{V}";
        }
    };

    assert_eq!(VOICING.apply("apata eke").unwrap(), "abada ege");
}

#[test]
fn correspondence_maps_must_cover_every_possible_capture() {
    const INCOMPLETE: RuleSet<'static> = sound_laws! {
        classes { STOPS = ["p", "t", "k"]; }
        maps { VOICE = ["p" => "b", "t" => "d"]; }
        rules { voice: "{stop:STOPS}" => "{stop|VOICE}"; }
    };

    let error = INCOMPLETE.compile().unwrap_err();
    assert!(error.message().contains("does not cover"));
    assert!(error.message().contains('k'));
}

#[test]
fn excluded_environments_override_positive_environments() {
    const LOSS: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e", "i"]; }
        rules {
            intervocalic_s_loss: "s" => "" / "{V}" _ "{V}" unless "i" _ "";
        }
    };

    assert_eq!(LOSS.apply("asa isi ese").unwrap(), "aa isi ee");

    const CAPTURED_EXCLUSION: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        rules {
            no_loss_between_identicals: "s" => "" / "{v:V}" _ "{V}"
                unless "{=v}" _ "{=v}";
        }
    };
    assert_eq!(
        CAPTURED_EXCLUSION.apply("asa ase ese esa").unwrap(),
        "asa ae ese ea"
    );
}

#[test]
fn excluded_environments_cannot_introduce_captures() {
    const INVALID: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        rules { bad: "s" => "" unless "{v:V}" _ ""; }
    };

    assert!(
        INVALID
            .compile()
            .unwrap_err()
            .message()
            .contains("cannot declare captures")
    );
}

#[test]
fn rule_direction_controls_overlap_selection() {
    const LEFT: RuleSet<'static> = sound_laws! {
        classes {}
        rules { collapse: "aa" => "X"; }
    };
    const RIGHT: RuleSet<'static> = sound_laws! {
        classes {}
        rules { collapse[rtl]: "aa" => "X"; }
    };

    assert_eq!(LEFT.apply("aaa").unwrap(), "Xa");
    assert_eq!(RIGHT.apply("aaa").unwrap(), "aX");
}

#[test]
fn once_applies_at_the_first_match_in_the_selected_direction() {
    const FIRST: RuleSet<'static> = sound_laws! {
        classes {}
        rules { mark[once]: "a" => "X"; }
    };
    const LAST: RuleSet<'static> = sound_laws! {
        classes {}
        rules {
            mark[rtl, once]: "a" => "X";
            insert_last[rtl, once]: "" => "!";
        }
    };

    assert_eq!(FIRST.apply("aaa").unwrap(), "Xaa");
    assert_eq!(LAST.apply("aaa").unwrap(), "aaX!");
}

#[test]
fn quantified_captures_are_greedy_but_backtrack() {
    const CLUSTERS: RuleSet<'static> = sound_laws! {
        classes {
            V = ["a", "e"];
            C = ["s", "t", "r", "p"];
        }
        rules {
            move_onset: "{onset:C+}{v:V}" => "{v}{onset}";
        }
    };
    assert_eq!(CLUSTERS.apply("stra").unwrap(), "astr");

    const OPTIONAL: RuleSet<'static> = sound_laws! {
        classes { V = ["a"]; C = ["p"]; }
        rules { copy: "{onset:C?}{v:V}" => "{v}{onset}"; }
    };
    assert_eq!(OPTIONAL.apply("apa").unwrap(), "aap");

    const ZERO_OR_MORE: RuleSet<'static> = sound_laws! {
        classes { V = ["a"]; C = ["p"]; }
        rules { move: "{onset:C*}{v:V}" => "{v}{onset}"; }
    };
    assert_eq!(ZERO_OR_MORE.apply("ppa").unwrap(), "app");
}

#[test]
fn backreferences_enforce_identity() {
    const SHORTEN: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e", "i", "o", "u"]; }
        rules { identical_vowels: "{v:V}{=v}" => "{v}"; }
    };
    assert_eq!(SHORTEN.apply("aardvark see").unwrap(), "ardvark se");
    assert_eq!(SHORTEN.apply("ae").unwrap(), "ae");

    const BETWEEN_IDENTICAL_VOWELS: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        rules { intervocalic: "x" => "j" / "{v:V}" _ "{=v}"; }
    };
    assert_eq!(
        BETWEEN_IDENTICAL_VOWELS.apply("axa exe").unwrap(),
        "aja eje"
    );
    assert_eq!(BETWEEN_IDENTICAL_VOWELS.apply("axe").unwrap(), "axe");
}

#[test]
fn anchors_and_context_captures_work_on_unicode_boundaries() {
    const CONTEXT: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "æ"]; }
        rules {
            initial_h_loss: "h" => "" / "^" _ "";
            final_devoice: "b" => "p" / "" _ "$";
            echo_left_vowel: "t" => "{v}t" / "{v:V}" _ "";
        }
    };
    assert_eq!(CONTEXT.apply("hatab").unwrap(), "aatap");
    assert_eq!(CONTEXT.apply("hæt").unwrap(), "ææt");
}

#[test]
fn word_boundaries_are_distinct_from_complete_form_anchors() {
    const WORDS: RuleSet<'static> = sound_laws! {
        classes {}
        rules {
            initial_h_loss: "h" => "" / "#" _ "";
            final_devoice: "b" => "p" / "" _ "#";
            literal_hash: r"\#" => "number";
        }
    };

    assert_eq!(
        WORDS.apply("hab ahab\thæb #").unwrap(),
        "ap ahap\tæp number"
    );
}

#[test]
fn multi_scalar_class_members_are_tried_longest_first() {
    const AFFRICATES: RuleSet<'static> = sound_laws! {
        classes {
            C = ["t", "ts"];
            V = ["a"];
        }
        rules { swap: "{c:C}{v:V}" => "{v}{c}"; }
    };
    assert_eq!(AFFRICATES.apply("tsa").unwrap(), "ats");
}

#[test]
fn inline_literal_alternatives_support_sequences_captures_and_quantifiers() {
    const ALTERNATIVES: RuleSet<'static> = sound_laws! {
        classes {}
        maps { RAISE = ["a" => "e", "ai" => "ei"]; }
        rules {
            raise: "{v:[a|ai]}" => "{v|RAISE}";
            move_cluster: "{cluster:[st|p]+}u" => "u{cluster}";
        }
    };

    assert_eq!(ALTERNATIVES.apply("a ai stpu").unwrap(), "e ei ustp");

    const ESCAPED_SEPARATOR: RuleSet<'static> = sound_laws! {
        classes {}
        rules { mark: r"{x:[a\|b|c]}" => "[{x}]"; }
    };
    assert_eq!(ESCAPED_SEPARATOR.apply("a|bc").unwrap(), "[a|b][c]");
}

#[test]
fn finite_class_expressions_support_union_intersection_and_difference() {
    const SETS: RuleSet<'static> = sound_laws! {
        classes {
            C = ["p", "t", "k", "s", "m"];
            STOP = ["p", "t", "k"];
            CORONAL = ["t", "s"];
            V = ["a", "e"];
        }
        rules {
            mark_coronal_stop: "{x:STOP&CORONAL}" => "<{x}>";
            mark_non_labial_consonant: "{x:C-[p|m]}" => "[{x}]";
            mark_remaining_segment: "{x:C|V}" => "({x})";
        }
    };

    assert_eq!(
        SETS.apply("ptksmae").unwrap(),
        "(p)<[(t)]>[(k)][(s)](m)(a)(e)"
    );
}

#[test]
fn negated_classes_and_wildcards_capture_unicode_scalars() {
    const GENERIC: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        rules {
            mark_non_vowels: "{x:!V}" => "[{x}]";
        }
    };
    assert_eq!(GENERIC.apply("aże").unwrap(), "a[ż]e");

    const REVERSE_TWO: RuleSet<'static> = sound_laws! {
        classes {}
        rules { reverse: "{a:.}{b:.}" => "{b}{a}"; }
    };
    assert_eq!(REVERSE_TWO.apply("żæ").unwrap(), "æż");
}

#[test]
fn one_rule_is_simultaneous_and_rules_are_ordered() {
    const ORDERED: RuleSet<'static> = sound_laws! {
        classes {}
        rules {
            double_a: "a" => "aa";
            raise: "a" => "e";
        }
    };
    assert_eq!(ORDERED.apply("aa").unwrap(), "eeee");
}

#[test]
fn empty_targets_insert_once_at_each_eligible_boundary() {
    const EPENTHESIS: RuleSet<'static> = sound_laws! {
        classes { C = ["k", "t"]; }
        rules { schwa: "" => "ə" / "{C}" _ "{C}"; }
    };
    assert_eq!(EPENTHESIS.apply("akta").unwrap(), "akəta");

    const EVERY_BOUNDARY: RuleSet<'static> = sound_laws! {
        classes {}
        rules { mark: "" => "."; }
    };
    assert_eq!(EVERY_BOUNDARY.apply("żæ").unwrap(), ".ż.æ.");

    const CONTEXT_CAPTURE: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        rules { break_hiatus: "" => "{v}j" / "{v:V}" _ "{=v}"; }
    };
    assert_eq!(CONTEXT_CAPTURE.apply("aa ae").unwrap(), "aaja ae");

    // Only a target of no atoms matches nothing; iterative insertions reach
    // byte zero right to left, and an empty insertion changes nothing.
    const EDGES: RuleSet<'static> = sound_laws! {
        classes { B = ["b"]; }
        rules {
            nullable: "{B?}" => "x";
            mark[rtl, iterative]: "" => "!";
            nothing: "" => "";
        }
    };
    assert_eq!(EDGES.apply("ab").unwrap(), "!a!x!");

    // Right to left and one at a time: the insertion on the right is read
    // by the next match, which it rules out at byte zero.
    const RIGHT_FIRST: RuleSet<'static> = sound_laws! {
        classes {}
        rules { mark[rtl, iterative]: "" => "🙂" / "" _ "éé"; }
    };
    assert_eq!(RIGHT_FIRST.apply("ééé").unwrap(), "é🙂éé");
}

#[test]
fn boundary_insertions_are_ordered_but_not_self_recursive() {
    const ORDERED: RuleSet<'static> = sound_laws! {
        classes {}
        rules {
            initial_a: "^" => "a";
            raise: "a" => "e";
        }
    };
    assert_eq!(ORDERED.apply("pa").unwrap(), "epe");
}

#[test]
fn compiler_bounds_recursive_pattern_depth() {
    let target = "{X}".repeat(257);
    let classes = [Class::new("X", &["x"])];
    let rules = [Rule::new("too_deep", &target, "y")];
    let error = RuleSet::new(&classes, &rules).compile().unwrap_err();
    assert!(error.message().contains("maximum is 256"));
}

#[test]
fn invalid_programs_report_the_rule_and_cause() {
    const UNKNOWN_CLASS: RuleSet<'static> = sound_laws! {
        classes {}
        rules { bad: "{x:MISSING}" => "{x}"; }
    };
    let error = UNKNOWN_CLASS.compile().unwrap_err();
    assert_eq!(error.rule(), Some("bad"));
    assert!(error.message().contains("unknown class `MISSING`"));

    const UNKNOWN_CAPTURE: RuleSet<'static> = sound_laws! {
        classes {}
        rules { bad: "x" => "{missing}"; }
    };
    assert!(UNKNOWN_CAPTURE.compile().is_err());

    let classes = [Class::new("X", &["x", "x"])];
    let rules = [Rule::new("duplicate_member", "{X}", "y")];
    assert!(RuleSet::new(&classes, &rules).compile().is_err());
}

#[test]
fn metacharacters_can_be_escaped() {
    const ESCAPED: RuleSet<'static> = sound_laws! {
        classes {}
        rules { braces: r"\{x\}\$" => r"\^"; }
    };
    assert_eq!(ESCAPED.apply("{x}$").unwrap(), "^");
}

#[test]
fn iterative_rules_read_what_they_wrote_behind_them() {
    // Turkish harmony as one law: a suffix's `A` and `I` take their value
    // from the nearest vowel before them, as written.
    const HARMONY: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e", "ı", "i", "o", "ö", "u", "ü"]; }
        agreements {
            AGREE = [
                ("A", "a") => "a", ("A", "ı") => "a", ("A", "o") => "a", ("A", "u") => "a",
                ("A", "e") => "e", ("A", "i") => "e", ("A", "ö") => "e", ("A", "ü") => "e",
                ("A", "") => "e",
                ("I", "a") => "ı", ("I", "ı") => "ı", ("I", "o") => "u", ("I", "u") => "u",
                ("I", "e") => "i", ("I", "i") => "i", ("I", "ö") => "ü", ("I", "ü") => "ü",
                ("I", "") => "i",
            ];
        }
        rules {
            harmony[iterative]: "{x:[A|I]}" => "{x|AGREE[t]}" / "{t:V?}{gap:!V*}" _ "";
        }
    };
    let program = HARMONY.compile().unwrap();
    assert_eq!(program.apply("evlArImIzdA"), "evlerimizde");
    assert_eq!(program.apply("kitaplArImIzdA"), "kitaplarımızda");
    // The plural's `a` decides the genitive, not the stem's `u`.
    assert_eq!(program.apply("buzlArIn"), "buzların");
    assert_eq!(program.apply("gözlArI"), "gözleri");
    // No vowel before it: the empty key's value.
    assert_eq!(program.apply("tvdA"), "tvde");

    // The same rule matching on its input reads the stem's vowel through
    // the suffix it hasn't written yet.
    let rules =
        [Rule::new("harmony", "{x:[A|I]}", "{x|AGREE[t]}").in_context("{t:V?}{gap:!V*}", "")];
    let simultaneous = RuleSet::new_with_maps(HARMONY.classes(), HARMONY.maps(), &rules);
    assert_eq!(simultaneous.apply("buzlArIn").unwrap(), "buzlarun");
}

#[test]
fn agreement_maps_must_cover_every_pair() {
    const GAP: RuleSet<'static> = sound_laws! {
        classes { V = ["a", "e"]; }
        agreements { AGREE = [("A", "a") => "a", ("A", "e") => "e"]; }
        rules { harmony[iterative]: "{x:[A]}" => "{x|AGREE[t]}" / "{t:V?}{gap:!V*}" _ ""; }
    };
    // `t` may match nothing: the map needs the empty key too.
    let error = GAP.compile().unwrap_err();
    assert!(error.message().contains("does not cover"), "{error}");

    // Plain-map syntax `{x|AGREE}` cannot refer to an agreement map.
    const WRONG_KIND: RuleSet<'static> = sound_laws! {
        classes {}
        agreements { AGREE = [("A", "a") => "a"]; }
        rules { bad: "{x:[A]}" => "{x|AGREE}"; }
    };
    let error = WRONG_KIND.compile().unwrap_err();
    assert!(error.message().contains("unknown map"), "{error}");
}

#[test]
fn look_ahead_matches_where_nothing_of_a_class_follows() {
    // Unstressed `о` after a hushing letter is written `е`: no stress mark
    // follows it, at the word's end too.
    const UNSTRESSED: RuleSet<'static> = sound_laws! {
        classes { STRESS = ["\u{301}"]; }
        rules { front: "о" => "е" / "{[ш|ж]}" _ "{?!STRESS}"; }
    };
    let program = UNSTRESSED.compile().unwrap();
    assert_eq!(program.apply("ножом"), "ножем");
    assert_eq!(program.apply("ножо\u{301}м"), "ножо\u{301}м");
    assert_eq!(program.apply("шо"), "ше");
}

#[test]
fn a_right_context_with_alternatives_keeps_no_capture_for_the_replacement() {
    // Alternatives are matched as one: a capture the replacement reads would
    // be lost.
    let classes = [Class::new("V", &["e", "o"])];
    let rules = [Rule::new("r", "a", "{x}")
        .in_context("", "{x:V}")
        .or_before(&["b"])];
    assert!(RuleSet::new(&classes, &rules).compile().is_err());
    // One read inside its own alternative is kept there.
    let rules = [Rule::new("r", "a", "x")
        .in_context("", "{v:V}{=v}")
        .or_before(&["b"])];
    for (input, output) in [("aee", "xee"), ("aeo", "aeo"), ("ae", "ae"), ("ab", "xb")] {
        assert_eq!(
            RuleSet::new(&classes, &rules).apply(input),
            Ok(output.to_string())
        );
    }
    // Nowhere else: not in another alternative, nor in an exclusion.
    for rules in [
        [Rule::new("r", "a", "x")
            .in_context("", "{v:V}c")
            .or_before(&["{=v}"])],
        [Rule::new("r", "a", "x")
            .in_context("", "{v:V}{=v}")
            .or_before(&["b"])
            .unless_context("", "{=v}e")],
    ] {
        assert!(RuleSet::new(&classes, &rules).compile().is_err());
    }
    let rules = [Rule::new("r", "a", "{x}").in_context("", "{x:V}")];
    assert_eq!(
        RuleSet::new(&classes, &rules).apply("ae"),
        Ok("ee".to_string())
    );
}

#[test]
fn escaped_brackets_and_braces_are_literal_alternatives() {
    for (pattern, input, want) in [
        (r"{[\]]}", "a]b", "a_b"),
        (r"{[\[]}", "a[b", "a_b"),
        (r"{[\}]}", "a}b", "a_b"),
        (r"{[\]|x]}", "x]", "__"),
    ] {
        let rules = [Rule::new("r", pattern, "_")];
        assert_eq!(
            RuleSet::new(&[], &rules).apply(input),
            Ok(want.to_string()),
            "{pattern}"
        );
    }
}

#[test]
fn harmony_reads_the_nearest_tier_letter_as_written_or_none() {
    let classes: [Class; 0] = [];
    let maps = [Map::keyed(
        "m",
        &[
            ("E", "a", "a"),
            ("E", "e", "e"),
            ("E", " ", "e"),
            ("E", "", "e"),
        ],
    )];
    let rules = [Rule::new("h", "{x:[E]}", "{x|m[t]}")
        .in_context("{t:[ |a|e]?}{g:![ |a|e]*}", "")
        .iterative()];
    let set = RuleSet::new_with_maps(&classes, &maps, &rules);
    // None before the first `E`; the second reads what the first became.
    assert_eq!(set.apply("kEtEk"), Ok("ketek".to_string()));
    assert_eq!(set.apply("aktEkE"), Ok("aktaka".to_string()));
    // A space is on the tier: a word of a phrase starts afresh.
    assert_eq!(set.apply("ak tE"), Ok("ak te".to_string()));
}
