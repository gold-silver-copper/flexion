//! Prefixes words inflect behind. A word that begins with one inflects as the
//! rest of it does: a separable prefix goes where the cell puts it (`Before`
//! the rest, written together, or `After` it, as a word of its own); an
//! inseparable one stays in front, takes off the front of the rest's form
//! what the cell says, and meets it as `junctions` says. How likely a word is to do either is how many of the
//! dictionary's words with its prefix do.

use flexion::Placement::*;
use flexion::{Prefix, PrefixCounts, Prefixes, Separation};
use std::borrow::Cow;

/// 40 prefixes and 172 words that go against most with theirs.
pub(super) const PREFIXES: Prefixes<'static> = Prefixes {
    prefixes: Cow::Borrowed(&[
        Prefix {
            letters: Cow::Borrowed("αμφι"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("αν"),
            counts: flexion::valid!(PrefixCounts::new(0, 23, 26)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("ανα"),
            counts: flexion::valid!(PrefixCounts::new(0, 49, 53)),
        },
        Prefix {
            letters: Cow::Borrowed("αντ"),
            counts: flexion::valid!(PrefixCounts::new(0, 15, 16)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("αντι"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("απ"),
            counts: flexion::valid!(PrefixCounts::new(0, 32, 42)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("απο"),
            counts: flexion::valid!(PrefixCounts::new(0, 49, 51)),
        },
        Prefix {
            letters: Cow::Borrowed("αφ"),
            counts: flexion::valid!(PrefixCounts::new(0, 4, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("δι"),
            counts: flexion::valid!(PrefixCounts::new(0, 26, 29)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("δια"),
            counts: flexion::valid!(PrefixCounts::new(0, 39, 43)),
        },
        Prefix {
            letters: Cow::Borrowed("εγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 16)),
        },
        Prefix {
            letters: Cow::Borrowed("εισ"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("εκ"),
            counts: flexion::valid!(PrefixCounts::new(0, 40, 51)),
        },
        Prefix {
            letters: Cow::Borrowed("εμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 18, 21)),
        },
        Prefix {
            letters: Cow::Borrowed("εν"),
            counts: flexion::valid!(PrefixCounts::new(0, 23, 35)),
        },
        Prefix {
            letters: Cow::Borrowed("εξ"),
            counts: flexion::valid!(PrefixCounts::new(0, 22, 33)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("επ"),
            counts: flexion::valid!(PrefixCounts::new(0, 46, 59)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("επι"),
            counts: flexion::valid!(PrefixCounts::new(0, 58, 58)),
        },
        Prefix {
            letters: Cow::Borrowed("εσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 4, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("εφ"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 12)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("καθ"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 15)),
        },
        Prefix {
            letters: Cow::Borrowed("κατ"),
            counts: flexion::valid!(PrefixCounts::new(0, 27, 34)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("κατα"),
            counts: flexion::valid!(PrefixCounts::new(0, 35, 41)),
        },
        Prefix {
            letters: Cow::Borrowed("μετ"),
            counts: flexion::valid!(PrefixCounts::new(0, 8, 9)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("μετα"),
            counts: flexion::valid!(PrefixCounts::new(0, 13, 13)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 8, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυν"),
            counts: flexion::valid!(PrefixCounts::new(0, 12, 19)),
        },
        Prefix {
            letters: Cow::Borrowed("παρ"),
            counts: flexion::valid!(PrefixCounts::new(0, 20, 24)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("παρα"),
            counts: flexion::valid!(PrefixCounts::new(0, 20, 21)),
        },
        Prefix {
            letters: Cow::Borrowed("περι"),
            counts: flexion::valid!(PrefixCounts::new(0, 18, 29)),
        },
        Prefix {
            letters: Cow::Borrowed("προ"),
            counts: flexion::valid!(PrefixCounts::new(0, 55, 70)),
        },
        Prefix {
            letters: Cow::Borrowed("προσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 32, 33)),
        },
        Prefix {
            letters: Cow::Borrowed("συ"),
            counts: flexion::valid!(PrefixCounts::new(0, 32, 32)),
        },
        Prefix {
            letters: Cow::Borrowed("συγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 9, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("συμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 14, 18)),
        },
        Prefix {
            letters: Cow::Borrowed("συν"),
            counts: flexion::valid!(PrefixCounts::new(0, 23, 26)),
        },
        Prefix {
            letters: Cow::Borrowed("υπ"),
            counts: flexion::valid!(PrefixCounts::new(0, 17, 17)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("υπερ"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("υπο"),
            counts: flexion::valid!(PrefixCounts::new(0, 22, 23)),
        },
    ]),
    listed: Cow::Borrowed(&[
        (Cow::Borrowed("αμφιεπω"), Separation::Neither),
        (Cow::Borrowed("αμφικαλυπτω"), Separation::Neither),
        (Cow::Borrowed("αμφιστημι"), Separation::Neither),
        (Cow::Borrowed("αναγκαζω"), Separation::Neither),
        (Cow::Borrowed("αναζω"), Separation::Neither),
        (Cow::Borrowed("αναιρεω"), Separation::Neither),
        (Cow::Borrowed("αναισσω"), Separation::Neither),
        (Cow::Borrowed("αναπτω"), Separation::Neither),
        (Cow::Borrowed("ανερχομαι"), Separation::Neither),
        (Cow::Borrowed("ανιστημι"), Separation::Neither),
        (Cow::Borrowed("αντεχω"), Separation::Neither),
        (Cow::Borrowed("απαγχονιζω"), Separation::Neither),
        (Cow::Borrowed("απαγχω"), Separation::Neither),
        (Cow::Borrowed("απανιστημι"), Separation::Neither),
        (Cow::Borrowed("απαξιοω"), Separation::Neither),
        (Cow::Borrowed("απειλεω"), Separation::Neither),
        (Cow::Borrowed("απειμι"), Separation::Neither),
        (Cow::Borrowed("απελευθεροω"), Separation::Neither),
        (Cow::Borrowed("απερχομαι"), Separation::Neither),
        (Cow::Borrowed("απεχω"), Separation::Neither),
        (Cow::Borrowed("αποζω"), Separation::Neither),
        (Cow::Borrowed("απορεω"), Separation::Neither),
        (Cow::Borrowed("αποστατεω"), Separation::Neither),
        (Cow::Borrowed("αφελκω"), Separation::Inseparable),
        (Cow::Borrowed("αφιημι"), Separation::Inseparable),
        (Cow::Borrowed("αφραινω"), Separation::Inseparable),
        (Cow::Borrowed("αφυπνιζω"), Separation::Inseparable),
        (Cow::Borrowed("διαιρεω"), Separation::Neither),
        (Cow::Borrowed("διαιταω"), Separation::Neither),
        (Cow::Borrowed("διακονεω"), Separation::Neither),
        (Cow::Borrowed("διαπυνθανομαι"), Separation::Neither),
        (Cow::Borrowed("διηγεομαι"), Separation::Neither),
        (Cow::Borrowed("διιστημι"), Separation::Neither),
        (Cow::Borrowed("διωκω"), Separation::Neither),
        (Cow::Borrowed("εγγιζω"), Separation::Neither),
        (Cow::Borrowed("εγειρω"), Separation::Neither),
        (Cow::Borrowed("εγκαθιστημι"), Separation::Neither),
        (Cow::Borrowed("εγκαλεω"), Separation::Neither),
        (Cow::Borrowed("εγκαταλεγω"), Separation::Neither),
        (Cow::Borrowed("εισαγω"), Separation::Neither),
        (Cow::Borrowed("εισακουω"), Separation::Neither),
        (Cow::Borrowed("εισαναβαινω"), Separation::Neither),
        (Cow::Borrowed("εκγαμιζω"), Separation::Neither),
        (Cow::Borrowed("εκδιωκω"), Separation::Neither),
        (Cow::Borrowed("εκδυω"), Separation::Neither),
        (Cow::Borrowed("εκκαλεω"), Separation::Neither),
        (Cow::Borrowed("εκκρυπτω"), Separation::Neither),
        (Cow::Borrowed("εκλεγω"), Separation::Neither),
        (Cow::Borrowed("εκλυτροω"), Separation::Neither),
        (Cow::Borrowed("εκτεινω"), Separation::Neither),
        (Cow::Borrowed("εκτιθημι"), Separation::Neither),
        (Cow::Borrowed("εκφερω"), Separation::Neither),
        (Cow::Borrowed("εκχεω"), Separation::Neither),
        (Cow::Borrowed("εμπηγνυμι"), Separation::Neither),
        (Cow::Borrowed("εμπιμπρημι"), Separation::Neither),
        (Cow::Borrowed("εμπολαω"), Separation::Neither),
        (Cow::Borrowed("εναιρω"), Separation::Neither),
        (Cow::Borrowed("εναντιοομαι"), Separation::Neither),
        (Cow::Borrowed("εναριζω"), Separation::Neither),
        (Cow::Borrowed("εναττικιζω"), Separation::Neither),
        (Cow::Borrowed("ενδεω"), Separation::Neither),
        (Cow::Borrowed("ενδυω"), Separation::Neither),
        (Cow::Borrowed("ενιημι"), Separation::Neither),
        (Cow::Borrowed("ενιστημι"), Separation::Neither),
        (Cow::Borrowed("εννυμι"), Separation::Neither),
        (Cow::Borrowed("ενοραω"), Separation::Neither),
        (Cow::Borrowed("εντυγχανω"), Separation::Neither),
        (Cow::Borrowed("ενυπνιαζω"), Separation::Neither),
        (Cow::Borrowed("εξαγρεω"), Separation::Neither),
        (Cow::Borrowed("εξαιρεω"), Separation::Neither),
        (Cow::Borrowed("εξαιρω"), Separation::Neither),
        (Cow::Borrowed("εξαναλυω"), Separation::Neither),
        (Cow::Borrowed("εξαπτω"), Separation::Neither),
        (Cow::Borrowed("εξειμι"), Separation::Neither),
        (Cow::Borrowed("εξεταζω"), Separation::Neither),
        (Cow::Borrowed("εξικνεομαι"), Separation::Neither),
        (Cow::Borrowed("εξιστημι"), Separation::Neither),
        (Cow::Borrowed("εξυβριζω"), Separation::Neither),
        (Cow::Borrowed("εξυπηρετεω"), Separation::Neither),
        (Cow::Borrowed("επαινεω"), Separation::Neither),
        (Cow::Borrowed("επαλθαινω"), Separation::Neither),
        (Cow::Borrowed("επαλθεω"), Separation::Neither),
        (Cow::Borrowed("επαναλυω"), Separation::Neither),
        (Cow::Borrowed("επανερχομαι"), Separation::Neither),
        (Cow::Borrowed("επαπολυω"), Separation::Neither),
        (Cow::Borrowed("επειγω"), Separation::Neither),
        (Cow::Borrowed("επειμι"), Separation::Neither),
        (Cow::Borrowed("επερχομαι"), Separation::Neither),
        (Cow::Borrowed("επεφνον"), Separation::Neither),
        (Cow::Borrowed("επεχω"), Separation::Neither),
        (Cow::Borrowed("επομαι"), Separation::Neither),
        (Cow::Borrowed("επορον"), Separation::Neither),
        (Cow::Borrowed("εσθιω"), Separation::Neither),
        (Cow::Borrowed("εστιαω"), Separation::Neither),
        (Cow::Borrowed("εφελκω"), Separation::Inseparable),
        (Cow::Borrowed("εφευρισκω"), Separation::Inseparable),
        (Cow::Borrowed("εφηκω"), Separation::Inseparable),
        (Cow::Borrowed("εφορμαω"), Separation::Inseparable),
        (Cow::Borrowed("εφορμεω"), Separation::Inseparable),
        (Cow::Borrowed("καθεζομαι"), Separation::Inseparable),
        (Cow::Borrowed("καθελκω"), Separation::Inseparable),
        (Cow::Borrowed("καθευδω"), Separation::Inseparable),
        (Cow::Borrowed("καθιδρυω"), Separation::Inseparable),
        (Cow::Borrowed("καθιζανω"), Separation::Inseparable),
        (Cow::Borrowed("καταθνησκω"), Separation::Neither),
        (Cow::Borrowed("καταλεγω"), Separation::Neither),
        (Cow::Borrowed("καταμυω"), Separation::Neither),
        (Cow::Borrowed("καταπετροω"), Separation::Neither),
        (Cow::Borrowed("καταργεω"), Separation::Neither),
        (Cow::Borrowed("καταφρονεω"), Separation::Neither),
        (Cow::Borrowed("κατειμι"), Separation::Neither),
        (Cow::Borrowed("κατειργω"), Separation::Neither),
        (Cow::Borrowed("κατερχομαι"), Separation::Neither),
        (Cow::Borrowed("κατεχω"), Separation::Neither),
        (Cow::Borrowed("κατηχιζω"), Separation::Neither),
        (Cow::Borrowed("κατοικεω"), Separation::Neither),
        (Cow::Borrowed("κατοικοφθορεω"), Separation::Neither),
        (Cow::Borrowed("μετεχω"), Separation::Neither),
        (Cow::Borrowed("ξυγκειμαι"), Separation::Neither),
        (Cow::Borrowed("ξυγκινδυνευω"), Separation::Neither),
        (Cow::Borrowed("ξυμμενω"), Separation::Neither),
        (Cow::Borrowed("ξυμπολεμεω"), Separation::Neither),
        (Cow::Borrowed("ξυμφερω"), Separation::Neither),
        (Cow::Borrowed("ξυναδικεω"), Separation::Neither),
        (Cow::Borrowed("ξυναιρεω"), Separation::Neither),
        (Cow::Borrowed("ξυνεπομαι"), Separation::Neither),
        (Cow::Borrowed("ξυνερχομαι"), Separation::Neither),
        (Cow::Borrowed("ξυνιημι"), Separation::Neither),
        (Cow::Borrowed("ξυνιστημι"), Separation::Neither),
        (Cow::Borrowed("ξυνναυμαχεω"), Separation::Neither),
        (Cow::Borrowed("παραινεω"), Separation::Neither),
        (Cow::Borrowed("παρηγορεω"), Separation::Neither),
        (Cow::Borrowed("παριστημι"), Separation::Neither),
        (Cow::Borrowed("παροραω"), Separation::Neither),
        (Cow::Borrowed("παρουσιαζω"), Separation::Neither),
        (Cow::Borrowed("περιειμι"), Separation::Neither),
        (Cow::Borrowed("περιεπω"), Separation::Neither),
        (Cow::Borrowed("περιεχω"), Separation::Neither),
        (Cow::Borrowed("περιθαλπω"), Separation::Neither),
        (Cow::Borrowed("περιιστημι"), Separation::Neither),
        (Cow::Borrowed("περικλειω"), Separation::Neither),
        (Cow::Borrowed("περιοραω"), Separation::Neither),
        (Cow::Borrowed("περισκοπεω"), Separation::Neither),
        (Cow::Borrowed("περισσευω"), Separation::Neither),
        (Cow::Borrowed("περιτειχιζω"), Separation::Neither),
        (Cow::Borrowed("περιτρεχω"), Separation::Neither),
        (Cow::Borrowed("προαγω"), Separation::Neither),
        (Cow::Borrowed("προαπανταω"), Separation::Neither),
        (Cow::Borrowed("προβαλλω"), Separation::Neither),
        (Cow::Borrowed("προειμι"), Separation::Neither),
        (Cow::Borrowed("προερχομαι"), Separation::Neither),
        (Cow::Borrowed("προιημι"), Separation::Neither),
        (Cow::Borrowed("προιστημι"), Separation::Neither),
        (Cow::Borrowed("προισχω"), Separation::Neither),
        (Cow::Borrowed("προκαλεω"), Separation::Neither),
        (Cow::Borrowed("προκαταλαμβανω"), Separation::Neither),
        (Cow::Borrowed("προκειμαι"), Separation::Neither),
        (Cow::Borrowed("προοραω"), Separation::Neither),
        (Cow::Borrowed("προοριζω"), Separation::Neither),
        (Cow::Borrowed("προσκυνεω"), Separation::Neither),
        (Cow::Borrowed("προτερεω"), Separation::Neither),
        (Cow::Borrowed("προυφειλω"), Separation::Neither),
        (Cow::Borrowed("συγκακουργεω"), Separation::Neither),
        (Cow::Borrowed("συμβουλευω"), Separation::Neither),
        (Cow::Borrowed("συμμαχεω"), Separation::Neither),
        (Cow::Borrowed("συμμαχομαι"), Separation::Neither),
        (Cow::Borrowed("συμπολεμεω"), Separation::Neither),
        (Cow::Borrowed("συνδεω"), Separation::Neither),
        (Cow::Borrowed("συνθραυω"), Separation::Neither),
        (Cow::Borrowed("συνναυμαχεω"), Separation::Neither),
        (Cow::Borrowed("υπερνικαω"), Separation::Neither),
        (Cow::Borrowed("υπονοεω"), Separation::Neither),
    ]),
    placement: Cow::Borrowed(&[
        Before, // IND_ACT_1_SG
        Before, // IND_ACT_1_DU
        Before, // IND_ACT_1_PL
        Before, // IND_ACT_2_SG
        Before, // IND_ACT_2_DU
        Before, // IND_ACT_2_PL
        Before, // IND_ACT_3_SG
        Before, // IND_ACT_3_DU
        Before, // IND_ACT_3_PL
        Before, // IND_MID_1_SG
        Before, // IND_MID_1_DU
        Before, // IND_MID_1_PL
        Before, // IND_MID_2_SG
        Before, // IND_MID_2_DU
        Before, // IND_MID_2_PL
        Before, // IND_MID_3_SG
        Before, // IND_MID_3_DU
        Before, // IND_MID_3_PL
        Before, // IND_PASS_1_SG
        Before, // IND_PASS_1_DU
        Before, // IND_PASS_1_PL
        Before, // IND_PASS_2_SG
        Before, // IND_PASS_2_DU
        Before, // IND_PASS_2_PL
        Before, // IND_PASS_3_SG
        Before, // IND_PASS_3_DU
        Before, // IND_PASS_3_PL
        Before, // SUBJ_ACT_1_SG
        Before, // SUBJ_ACT_1_DU
        Before, // SUBJ_ACT_1_PL
        Before, // SUBJ_ACT_2_SG
        Before, // SUBJ_ACT_2_DU
        Before, // SUBJ_ACT_2_PL
        Before, // SUBJ_ACT_3_SG
        Before, // SUBJ_ACT_3_DU
        Before, // SUBJ_ACT_3_PL
        Before, // SUBJ_MID_1_SG
        Before, // SUBJ_MID_1_DU
        Before, // SUBJ_MID_1_PL
        Before, // SUBJ_MID_2_SG
        Before, // SUBJ_MID_2_DU
        Before, // SUBJ_MID_2_PL
        Before, // SUBJ_MID_3_SG
        Before, // SUBJ_MID_3_DU
        Before, // SUBJ_MID_3_PL
        Before, // SUBJ_PASS_1_SG
        Before, // SUBJ_PASS_1_DU
        Before, // SUBJ_PASS_1_PL
        Before, // SUBJ_PASS_2_SG
        Before, // SUBJ_PASS_2_DU
        Before, // SUBJ_PASS_2_PL
        Before, // SUBJ_PASS_3_SG
        Before, // SUBJ_PASS_3_DU
        Before, // SUBJ_PASS_3_PL
        Before, // OPT_ACT_1_SG
        Before, // OPT_ACT_1_DU
        Before, // OPT_ACT_1_PL
        Before, // OPT_ACT_2_SG
        Before, // OPT_ACT_2_DU
        Before, // OPT_ACT_2_PL
        Before, // OPT_ACT_3_SG
        Before, // OPT_ACT_3_DU
        Before, // OPT_ACT_3_PL
        Before, // OPT_MID_1_SG
        Before, // OPT_MID_1_DU
        Before, // OPT_MID_1_PL
        Before, // OPT_MID_2_SG
        Before, // OPT_MID_2_DU
        Before, // OPT_MID_2_PL
        Before, // OPT_MID_3_SG
        Before, // OPT_MID_3_DU
        Before, // OPT_MID_3_PL
        Before, // OPT_PASS_1_SG
        Before, // OPT_PASS_1_DU
        Before, // OPT_PASS_1_PL
        Before, // OPT_PASS_2_SG
        Before, // OPT_PASS_2_DU
        Before, // OPT_PASS_2_PL
        Before, // OPT_PASS_3_SG
        Before, // OPT_PASS_3_DU
        Before, // OPT_PASS_3_PL
        Before, // PRESENT_IMPERATIVE_ACT_2_SG
        Before, // PRESENT_IMPERATIVE_ACT_2_DU
        Before, // PRESENT_IMPERATIVE_ACT_2_PL
        Before, // PRESENT_IMPERATIVE_ACT_3_SG
        Before, // PRESENT_IMPERATIVE_ACT_3_DU
        Before, // PRESENT_IMPERATIVE_ACT_3_PL
        Before, // PRESENT_IMPERATIVE_MID_2_SG
        Before, // PRESENT_IMPERATIVE_MID_2_DU
        Before, // PRESENT_IMPERATIVE_MID_2_PL
        Before, // PRESENT_IMPERATIVE_MID_3_SG
        Before, // PRESENT_IMPERATIVE_MID_3_DU
        Before, // PRESENT_IMPERATIVE_MID_3_PL
        Before, // PRESENT_IMPERATIVE_PASS_2_SG
        Before, // PRESENT_IMPERATIVE_PASS_2_DU
        Before, // PRESENT_IMPERATIVE_PASS_2_PL
        Before, // PRESENT_IMPERATIVE_PASS_3_SG
        Before, // PRESENT_IMPERATIVE_PASS_3_DU
        Before, // PRESENT_IMPERATIVE_PASS_3_PL
        Before, // IMPERFECT_ACT_1_SG
        Before, // IMPERFECT_ACT_1_DU
        Before, // IMPERFECT_ACT_1_PL
        Before, // IMPERFECT_ACT_2_SG
        Before, // IMPERFECT_ACT_2_DU
        Before, // IMPERFECT_ACT_2_PL
        Before, // IMPERFECT_ACT_3_SG
        Before, // IMPERFECT_ACT_3_DU
        Before, // IMPERFECT_ACT_3_PL
        Before, // IMPERFECT_MID_1_SG
        Before, // IMPERFECT_MID_1_DU
        Before, // IMPERFECT_MID_1_PL
        Before, // IMPERFECT_MID_2_SG
        Before, // IMPERFECT_MID_2_DU
        Before, // IMPERFECT_MID_2_PL
        Before, // IMPERFECT_MID_3_SG
        Before, // IMPERFECT_MID_3_DU
        Before, // IMPERFECT_MID_3_PL
        Before, // IMPERFECT_PASS_1_SG
        Before, // IMPERFECT_PASS_1_DU
        Before, // IMPERFECT_PASS_1_PL
        Before, // IMPERFECT_PASS_2_SG
        Before, // IMPERFECT_PASS_2_DU
        Before, // IMPERFECT_PASS_2_PL
        Before, // IMPERFECT_PASS_3_SG
        Before, // IMPERFECT_PASS_3_DU
        Before, // IMPERFECT_PASS_3_PL
        Before, // FUTURE_IND_ACT_1_SG
        Before, // FUTURE_IND_ACT_1_DU
        Before, // FUTURE_IND_ACT_1_PL
        Before, // FUTURE_IND_ACT_2_SG
        Before, // FUTURE_IND_ACT_2_DU
        Before, // FUTURE_IND_ACT_2_PL
        Before, // FUTURE_IND_ACT_3_SG
        Before, // FUTURE_IND_ACT_3_DU
        Before, // FUTURE_IND_ACT_3_PL
        Before, // FUTURE_IND_MID_1_SG
        Before, // FUTURE_IND_MID_1_DU
        Before, // FUTURE_IND_MID_1_PL
        Before, // FUTURE_IND_MID_2_SG
        Before, // FUTURE_IND_MID_2_DU
        Before, // FUTURE_IND_MID_2_PL
        Before, // FUTURE_IND_MID_3_SG
        Before, // FUTURE_IND_MID_3_DU
        Before, // FUTURE_IND_MID_3_PL
        Before, // FUTURE_IND_PASS_1_SG
        Before, // FUTURE_IND_PASS_1_DU
        Before, // FUTURE_IND_PASS_1_PL
        Before, // FUTURE_IND_PASS_2_SG
        Before, // FUTURE_IND_PASS_2_DU
        Before, // FUTURE_IND_PASS_2_PL
        Before, // FUTURE_IND_PASS_3_SG
        Before, // FUTURE_IND_PASS_3_DU
        Before, // FUTURE_IND_PASS_3_PL
        Before, // FUTURE_OPT_ACT_1_SG
        Before, // FUTURE_OPT_ACT_1_DU
        Before, // FUTURE_OPT_ACT_1_PL
        Before, // FUTURE_OPT_ACT_2_SG
        Before, // FUTURE_OPT_ACT_2_DU
        Before, // FUTURE_OPT_ACT_2_PL
        Before, // FUTURE_OPT_ACT_3_SG
        Before, // FUTURE_OPT_ACT_3_DU
        Before, // FUTURE_OPT_ACT_3_PL
        Before, // FUTURE_OPT_MID_1_SG
        Before, // FUTURE_OPT_MID_1_DU
        Before, // FUTURE_OPT_MID_1_PL
        Before, // FUTURE_OPT_MID_2_SG
        Before, // FUTURE_OPT_MID_2_DU
        Before, // FUTURE_OPT_MID_2_PL
        Before, // FUTURE_OPT_MID_3_SG
        Before, // FUTURE_OPT_MID_3_DU
        Before, // FUTURE_OPT_MID_3_PL
        Before, // FUTURE_OPT_PASS_1_SG
        Before, // FUTURE_OPT_PASS_1_DU
        Before, // FUTURE_OPT_PASS_1_PL
        Before, // FUTURE_OPT_PASS_2_SG
        Before, // FUTURE_OPT_PASS_2_DU
        Before, // FUTURE_OPT_PASS_2_PL
        Before, // FUTURE_OPT_PASS_3_SG
        Before, // FUTURE_OPT_PASS_3_DU
        Before, // FUTURE_OPT_PASS_3_PL
        Before, // AORIST_IND_ACT_1_SG
        Before, // AORIST_IND_ACT_1_DU
        Before, // AORIST_IND_ACT_1_PL
        Before, // AORIST_IND_ACT_2_SG
        Before, // AORIST_IND_ACT_2_DU
        Before, // AORIST_IND_ACT_2_PL
        Before, // AORIST_IND_ACT_3_SG
        Before, // AORIST_IND_ACT_3_DU
        Before, // AORIST_IND_ACT_3_PL
        Before, // AORIST_IND_MID_1_SG
        Before, // AORIST_IND_MID_1_DU
        Before, // AORIST_IND_MID_1_PL
        Before, // AORIST_IND_MID_2_SG
        Before, // AORIST_IND_MID_2_DU
        Before, // AORIST_IND_MID_2_PL
        Before, // AORIST_IND_MID_3_SG
        Before, // AORIST_IND_MID_3_DU
        Before, // AORIST_IND_MID_3_PL
        Before, // AORIST_IND_PASS_1_SG
        Before, // AORIST_IND_PASS_1_DU
        Before, // AORIST_IND_PASS_1_PL
        Before, // AORIST_IND_PASS_2_SG
        Before, // AORIST_IND_PASS_2_DU
        Before, // AORIST_IND_PASS_2_PL
        Before, // AORIST_IND_PASS_3_SG
        Before, // AORIST_IND_PASS_3_DU
        Before, // AORIST_IND_PASS_3_PL
        Before, // AORIST_SUBJ_ACT_1_SG
        Before, // AORIST_SUBJ_ACT_1_DU
        Before, // AORIST_SUBJ_ACT_1_PL
        Before, // AORIST_SUBJ_ACT_2_SG
        Before, // AORIST_SUBJ_ACT_2_DU
        Before, // AORIST_SUBJ_ACT_2_PL
        Before, // AORIST_SUBJ_ACT_3_SG
        Before, // AORIST_SUBJ_ACT_3_DU
        Before, // AORIST_SUBJ_ACT_3_PL
        Before, // AORIST_SUBJ_MID_1_SG
        Before, // AORIST_SUBJ_MID_1_DU
        Before, // AORIST_SUBJ_MID_1_PL
        Before, // AORIST_SUBJ_MID_2_SG
        Before, // AORIST_SUBJ_MID_2_DU
        Before, // AORIST_SUBJ_MID_2_PL
        Before, // AORIST_SUBJ_MID_3_SG
        Before, // AORIST_SUBJ_MID_3_DU
        Before, // AORIST_SUBJ_MID_3_PL
        Before, // AORIST_SUBJ_PASS_1_SG
        Before, // AORIST_SUBJ_PASS_1_DU
        Before, // AORIST_SUBJ_PASS_1_PL
        Before, // AORIST_SUBJ_PASS_2_SG
        Before, // AORIST_SUBJ_PASS_2_DU
        Before, // AORIST_SUBJ_PASS_2_PL
        Before, // AORIST_SUBJ_PASS_3_SG
        Before, // AORIST_SUBJ_PASS_3_DU
        Before, // AORIST_SUBJ_PASS_3_PL
        Before, // AORIST_OPT_ACT_1_SG
        Before, // AORIST_OPT_ACT_1_DU
        Before, // AORIST_OPT_ACT_1_PL
        Before, // AORIST_OPT_ACT_2_SG
        Before, // AORIST_OPT_ACT_2_DU
        Before, // AORIST_OPT_ACT_2_PL
        Before, // AORIST_OPT_ACT_3_SG
        Before, // AORIST_OPT_ACT_3_DU
        Before, // AORIST_OPT_ACT_3_PL
        Before, // AORIST_OPT_MID_1_SG
        Before, // AORIST_OPT_MID_1_DU
        Before, // AORIST_OPT_MID_1_PL
        Before, // AORIST_OPT_MID_2_SG
        Before, // AORIST_OPT_MID_2_DU
        Before, // AORIST_OPT_MID_2_PL
        Before, // AORIST_OPT_MID_3_SG
        Before, // AORIST_OPT_MID_3_DU
        Before, // AORIST_OPT_MID_3_PL
        Before, // AORIST_OPT_PASS_1_SG
        Before, // AORIST_OPT_PASS_1_DU
        Before, // AORIST_OPT_PASS_1_PL
        Before, // AORIST_OPT_PASS_2_SG
        Before, // AORIST_OPT_PASS_2_DU
        Before, // AORIST_OPT_PASS_2_PL
        Before, // AORIST_OPT_PASS_3_SG
        Before, // AORIST_OPT_PASS_3_DU
        Before, // AORIST_OPT_PASS_3_PL
        Before, // AORIST_IMPERATIVE_ACT_2_SG
        Before, // AORIST_IMPERATIVE_ACT_2_DU
        Before, // AORIST_IMPERATIVE_ACT_2_PL
        Before, // AORIST_IMPERATIVE_ACT_3_SG
        Before, // AORIST_IMPERATIVE_ACT_3_DU
        Before, // AORIST_IMPERATIVE_ACT_3_PL
        Before, // AORIST_IMPERATIVE_MID_2_SG
        Before, // AORIST_IMPERATIVE_MID_2_DU
        Before, // AORIST_IMPERATIVE_MID_2_PL
        Before, // AORIST_IMPERATIVE_MID_3_SG
        Before, // AORIST_IMPERATIVE_MID_3_DU
        Before, // AORIST_IMPERATIVE_MID_3_PL
        Before, // AORIST_IMPERATIVE_PASS_2_SG
        Before, // AORIST_IMPERATIVE_PASS_2_DU
        Before, // AORIST_IMPERATIVE_PASS_2_PL
        Before, // AORIST_IMPERATIVE_PASS_3_SG
        Before, // AORIST_IMPERATIVE_PASS_3_DU
        Before, // AORIST_IMPERATIVE_PASS_3_PL
        Before, // PERFECT_IND_ACT_1_SG
        Before, // PERFECT_IND_ACT_1_DU
        Before, // PERFECT_IND_ACT_1_PL
        Before, // PERFECT_IND_ACT_2_SG
        Before, // PERFECT_IND_ACT_2_DU
        Before, // PERFECT_IND_ACT_2_PL
        Before, // PERFECT_IND_ACT_3_SG
        Before, // PERFECT_IND_ACT_3_DU
        Before, // PERFECT_IND_ACT_3_PL
        Before, // PERFECT_IND_MID_1_SG
        Before, // PERFECT_IND_MID_1_DU
        Before, // PERFECT_IND_MID_1_PL
        Before, // PERFECT_IND_MID_2_SG
        Before, // PERFECT_IND_MID_2_DU
        Before, // PERFECT_IND_MID_2_PL
        Before, // PERFECT_IND_MID_3_SG
        Before, // PERFECT_IND_MID_3_DU
        Before, // PERFECT_IND_MID_3_PL
        Before, // PERFECT_IND_PASS_1_SG
        Before, // PERFECT_IND_PASS_1_DU
        Before, // PERFECT_IND_PASS_1_PL
        Before, // PERFECT_IND_PASS_2_SG
        Before, // PERFECT_IND_PASS_2_DU
        Before, // PERFECT_IND_PASS_2_PL
        Before, // PERFECT_IND_PASS_3_SG
        Before, // PERFECT_IND_PASS_3_DU
        Before, // PERFECT_IND_PASS_3_PL
        Before, // PERFECT_SUBJ_ACT_1_SG
        Before, // PERFECT_SUBJ_ACT_1_DU
        Before, // PERFECT_SUBJ_ACT_1_PL
        Before, // PERFECT_SUBJ_ACT_2_SG
        Before, // PERFECT_SUBJ_ACT_2_DU
        Before, // PERFECT_SUBJ_ACT_2_PL
        Before, // PERFECT_SUBJ_ACT_3_SG
        Before, // PERFECT_SUBJ_ACT_3_DU
        Before, // PERFECT_SUBJ_ACT_3_PL
        Before, // PERFECT_SUBJ_MID_1_SG
        Before, // PERFECT_SUBJ_MID_1_DU
        Before, // PERFECT_SUBJ_MID_1_PL
        Before, // PERFECT_SUBJ_MID_2_SG
        Before, // PERFECT_SUBJ_MID_2_DU
        Before, // PERFECT_SUBJ_MID_2_PL
        Before, // PERFECT_SUBJ_MID_3_SG
        Before, // PERFECT_SUBJ_MID_3_DU
        Before, // PERFECT_SUBJ_MID_3_PL
        Before, // PERFECT_SUBJ_PASS_1_SG
        Before, // PERFECT_SUBJ_PASS_1_DU
        Before, // PERFECT_SUBJ_PASS_1_PL
        Before, // PERFECT_SUBJ_PASS_2_SG
        Before, // PERFECT_SUBJ_PASS_2_DU
        Before, // PERFECT_SUBJ_PASS_2_PL
        Before, // PERFECT_SUBJ_PASS_3_SG
        Before, // PERFECT_SUBJ_PASS_3_DU
        Before, // PERFECT_SUBJ_PASS_3_PL
        Before, // PERFECT_OPT_ACT_1_SG
        Before, // PERFECT_OPT_ACT_1_DU
        Before, // PERFECT_OPT_ACT_1_PL
        Before, // PERFECT_OPT_ACT_2_SG
        Before, // PERFECT_OPT_ACT_2_DU
        Before, // PERFECT_OPT_ACT_2_PL
        Before, // PERFECT_OPT_ACT_3_SG
        Before, // PERFECT_OPT_ACT_3_DU
        Before, // PERFECT_OPT_ACT_3_PL
        Before, // PERFECT_OPT_MID_1_SG
        Before, // PERFECT_OPT_MID_1_DU
        Before, // PERFECT_OPT_MID_1_PL
        Before, // PERFECT_OPT_MID_2_SG
        Before, // PERFECT_OPT_MID_2_DU
        Before, // PERFECT_OPT_MID_2_PL
        Before, // PERFECT_OPT_MID_3_SG
        Before, // PERFECT_OPT_MID_3_DU
        Before, // PERFECT_OPT_MID_3_PL
        Before, // PERFECT_OPT_PASS_1_SG
        Before, // PERFECT_OPT_PASS_1_DU
        Before, // PERFECT_OPT_PASS_1_PL
        Before, // PERFECT_OPT_PASS_2_SG
        Before, // PERFECT_OPT_PASS_2_DU
        Before, // PERFECT_OPT_PASS_2_PL
        Before, // PERFECT_OPT_PASS_3_SG
        Before, // PERFECT_OPT_PASS_3_DU
        Before, // PERFECT_OPT_PASS_3_PL
        Before, // PERFECT_IMPERATIVE_ACT_2_SG
        Before, // PERFECT_IMPERATIVE_ACT_2_DU
        Before, // PERFECT_IMPERATIVE_ACT_2_PL
        Before, // PERFECT_IMPERATIVE_ACT_3_SG
        Before, // PERFECT_IMPERATIVE_ACT_3_DU
        Before, // PERFECT_IMPERATIVE_ACT_3_PL
        Before, // PERFECT_IMPERATIVE_MID_2_SG
        Before, // PERFECT_IMPERATIVE_MID_2_DU
        Before, // PERFECT_IMPERATIVE_MID_2_PL
        Before, // PERFECT_IMPERATIVE_MID_3_SG
        Before, // PERFECT_IMPERATIVE_MID_3_DU
        Before, // PERFECT_IMPERATIVE_MID_3_PL
        Before, // PERFECT_IMPERATIVE_PASS_2_SG
        Before, // PERFECT_IMPERATIVE_PASS_2_DU
        Before, // PERFECT_IMPERATIVE_PASS_2_PL
        Before, // PERFECT_IMPERATIVE_PASS_3_SG
        Before, // PERFECT_IMPERATIVE_PASS_3_DU
        Before, // PERFECT_IMPERATIVE_PASS_3_PL
        Before, // PLUPERFECT_ACT_1_SG
        Before, // PLUPERFECT_ACT_1_DU
        Before, // PLUPERFECT_ACT_1_PL
        Before, // PLUPERFECT_ACT_2_SG
        Before, // PLUPERFECT_ACT_2_DU
        Before, // PLUPERFECT_ACT_2_PL
        Before, // PLUPERFECT_ACT_3_SG
        Before, // PLUPERFECT_ACT_3_DU
        Before, // PLUPERFECT_ACT_3_PL
        Before, // PLUPERFECT_MID_1_SG
        Before, // PLUPERFECT_MID_1_DU
        Before, // PLUPERFECT_MID_1_PL
        Before, // PLUPERFECT_MID_2_SG
        Before, // PLUPERFECT_MID_2_DU
        Before, // PLUPERFECT_MID_2_PL
        Before, // PLUPERFECT_MID_3_SG
        Before, // PLUPERFECT_MID_3_DU
        Before, // PLUPERFECT_MID_3_PL
        Before, // PLUPERFECT_PASS_1_SG
        Before, // PLUPERFECT_PASS_1_DU
        Before, // PLUPERFECT_PASS_1_PL
        Before, // PLUPERFECT_PASS_2_SG
        Before, // PLUPERFECT_PASS_2_DU
        Before, // PLUPERFECT_PASS_2_PL
        Before, // PLUPERFECT_PASS_3_SG
        Before, // PLUPERFECT_PASS_3_DU
        Before, // PLUPERFECT_PASS_3_PL
        Before, // FUTURE_PERFECT_IND_ACT_1_SG
        Before, // FUTURE_PERFECT_IND_ACT_1_DU
        Before, // FUTURE_PERFECT_IND_ACT_1_PL
        Before, // FUTURE_PERFECT_IND_ACT_2_SG
        Before, // FUTURE_PERFECT_IND_ACT_2_DU
        Before, // FUTURE_PERFECT_IND_ACT_2_PL
        Before, // FUTURE_PERFECT_IND_ACT_3_SG
        Before, // FUTURE_PERFECT_IND_ACT_3_DU
        Before, // FUTURE_PERFECT_IND_ACT_3_PL
        Before, // FUTURE_PERFECT_IND_MID_1_SG
        Before, // FUTURE_PERFECT_IND_MID_1_DU
        Before, // FUTURE_PERFECT_IND_MID_1_PL
        Before, // FUTURE_PERFECT_IND_MID_2_SG
        Before, // FUTURE_PERFECT_IND_MID_2_DU
        Before, // FUTURE_PERFECT_IND_MID_2_PL
        Before, // FUTURE_PERFECT_IND_MID_3_SG
        Before, // FUTURE_PERFECT_IND_MID_3_DU
        Before, // FUTURE_PERFECT_IND_MID_3_PL
        Before, // FUTURE_PERFECT_IND_PASS_1_SG
        Before, // FUTURE_PERFECT_IND_PASS_1_DU
        Before, // FUTURE_PERFECT_IND_PASS_1_PL
        Before, // FUTURE_PERFECT_IND_PASS_2_SG
        Before, // FUTURE_PERFECT_IND_PASS_2_DU
        Before, // FUTURE_PERFECT_IND_PASS_2_PL
        Before, // FUTURE_PERFECT_IND_PASS_3_SG
        Before, // FUTURE_PERFECT_IND_PASS_3_DU
        Before, // FUTURE_PERFECT_IND_PASS_3_PL
        Before, // FUTURE_PERFECT_OPT_ACT_1_SG
        Before, // FUTURE_PERFECT_OPT_ACT_1_DU
        Before, // FUTURE_PERFECT_OPT_ACT_1_PL
        Before, // FUTURE_PERFECT_OPT_ACT_2_SG
        Before, // FUTURE_PERFECT_OPT_ACT_2_DU
        Before, // FUTURE_PERFECT_OPT_ACT_2_PL
        Before, // FUTURE_PERFECT_OPT_ACT_3_SG
        Before, // FUTURE_PERFECT_OPT_ACT_3_DU
        Before, // FUTURE_PERFECT_OPT_ACT_3_PL
        Before, // FUTURE_PERFECT_OPT_MID_1_SG
        Before, // FUTURE_PERFECT_OPT_MID_1_DU
        Before, // FUTURE_PERFECT_OPT_MID_1_PL
        Before, // FUTURE_PERFECT_OPT_MID_2_SG
        Before, // FUTURE_PERFECT_OPT_MID_2_DU
        Before, // FUTURE_PERFECT_OPT_MID_2_PL
        Before, // FUTURE_PERFECT_OPT_MID_3_SG
        Before, // FUTURE_PERFECT_OPT_MID_3_DU
        Before, // FUTURE_PERFECT_OPT_MID_3_PL
        Before, // FUTURE_PERFECT_OPT_PASS_1_SG
        Before, // FUTURE_PERFECT_OPT_PASS_1_DU
        Before, // FUTURE_PERFECT_OPT_PASS_1_PL
        Before, // FUTURE_PERFECT_OPT_PASS_2_SG
        Before, // FUTURE_PERFECT_OPT_PASS_2_DU
        Before, // FUTURE_PERFECT_OPT_PASS_2_PL
        Before, // FUTURE_PERFECT_OPT_PASS_3_SG
        Before, // FUTURE_PERFECT_OPT_PASS_3_DU
        Before, // FUTURE_PERFECT_OPT_PASS_3_PL
        Before, // INFINITIVE_PRES_ACT
        Before, // INFINITIVE_PRES_MID
        Before, // INFINITIVE_PRES_PASS
        Before, // INFINITIVE_FUT_ACT
        Before, // INFINITIVE_FUT_MID
        Before, // INFINITIVE_FUT_PASS
        Before, // INFINITIVE_AOR_ACT
        Before, // INFINITIVE_AOR_MID
        Before, // INFINITIVE_AOR_PASS
        Before, // INFINITIVE_PERF_ACT
        Before, // INFINITIVE_PERF_MID
        Before, // INFINITIVE_PERF_PASS
        Before, // INFINITIVE_FUTP_ACT
        Before, // INFINITIVE_FUTP_MID
        Before, // INFINITIVE_FUTP_PASS
        Before, // PARTICIPLE_PRES_ACT
        Before, // PARTICIPLE_PRES_MID
        Before, // PARTICIPLE_PRES_PASS
        Before, // PARTICIPLE_FUT_ACT
        Before, // PARTICIPLE_FUT_MID
        Before, // PARTICIPLE_FUT_PASS
        Before, // PARTICIPLE_AOR_ACT
        Before, // PARTICIPLE_AOR_MID
        Before, // PARTICIPLE_AOR_PASS
        Before, // PARTICIPLE_PERF_ACT
        Before, // PARTICIPLE_PERF_MID
        Before, // PARTICIPLE_PERF_PASS
        Before, // PARTICIPLE_FUTP_ACT
        Before, // PARTICIPLE_FUTP_MID
        Before, // PARTICIPLE_FUTP_PASS
    ]),
    drops: Cow::Borrowed(&[
        Cow::Borrowed(""), // IND_ACT_1_SG
        Cow::Borrowed(""), // IND_ACT_1_DU
        Cow::Borrowed(""), // IND_ACT_1_PL
        Cow::Borrowed(""), // IND_ACT_2_SG
        Cow::Borrowed(""), // IND_ACT_2_DU
        Cow::Borrowed(""), // IND_ACT_2_PL
        Cow::Borrowed(""), // IND_ACT_3_SG
        Cow::Borrowed(""), // IND_ACT_3_DU
        Cow::Borrowed(""), // IND_ACT_3_PL
        Cow::Borrowed(""), // IND_MID_1_SG
        Cow::Borrowed(""), // IND_MID_1_DU
        Cow::Borrowed(""), // IND_MID_1_PL
        Cow::Borrowed(""), // IND_MID_2_SG
        Cow::Borrowed(""), // IND_MID_2_DU
        Cow::Borrowed(""), // IND_MID_2_PL
        Cow::Borrowed(""), // IND_MID_3_SG
        Cow::Borrowed(""), // IND_MID_3_DU
        Cow::Borrowed(""), // IND_MID_3_PL
        Cow::Borrowed(""), // IND_PASS_1_SG
        Cow::Borrowed(""), // IND_PASS_1_DU
        Cow::Borrowed(""), // IND_PASS_1_PL
        Cow::Borrowed(""), // IND_PASS_2_SG
        Cow::Borrowed(""), // IND_PASS_2_DU
        Cow::Borrowed(""), // IND_PASS_2_PL
        Cow::Borrowed(""), // IND_PASS_3_SG
        Cow::Borrowed(""), // IND_PASS_3_DU
        Cow::Borrowed(""), // IND_PASS_3_PL
        Cow::Borrowed(""), // SUBJ_ACT_1_SG
        Cow::Borrowed(""), // SUBJ_ACT_1_DU
        Cow::Borrowed(""), // SUBJ_ACT_1_PL
        Cow::Borrowed(""), // SUBJ_ACT_2_SG
        Cow::Borrowed(""), // SUBJ_ACT_2_DU
        Cow::Borrowed(""), // SUBJ_ACT_2_PL
        Cow::Borrowed(""), // SUBJ_ACT_3_SG
        Cow::Borrowed(""), // SUBJ_ACT_3_DU
        Cow::Borrowed(""), // SUBJ_ACT_3_PL
        Cow::Borrowed(""), // SUBJ_MID_1_SG
        Cow::Borrowed(""), // SUBJ_MID_1_DU
        Cow::Borrowed(""), // SUBJ_MID_1_PL
        Cow::Borrowed(""), // SUBJ_MID_2_SG
        Cow::Borrowed(""), // SUBJ_MID_2_DU
        Cow::Borrowed(""), // SUBJ_MID_2_PL
        Cow::Borrowed(""), // SUBJ_MID_3_SG
        Cow::Borrowed(""), // SUBJ_MID_3_DU
        Cow::Borrowed(""), // SUBJ_MID_3_PL
        Cow::Borrowed(""), // SUBJ_PASS_1_SG
        Cow::Borrowed(""), // SUBJ_PASS_1_DU
        Cow::Borrowed(""), // SUBJ_PASS_1_PL
        Cow::Borrowed(""), // SUBJ_PASS_2_SG
        Cow::Borrowed(""), // SUBJ_PASS_2_DU
        Cow::Borrowed(""), // SUBJ_PASS_2_PL
        Cow::Borrowed(""), // SUBJ_PASS_3_SG
        Cow::Borrowed(""), // SUBJ_PASS_3_DU
        Cow::Borrowed(""), // SUBJ_PASS_3_PL
        Cow::Borrowed(""), // OPT_ACT_1_SG
        Cow::Borrowed(""), // OPT_ACT_1_DU
        Cow::Borrowed(""), // OPT_ACT_1_PL
        Cow::Borrowed(""), // OPT_ACT_2_SG
        Cow::Borrowed(""), // OPT_ACT_2_DU
        Cow::Borrowed(""), // OPT_ACT_2_PL
        Cow::Borrowed(""), // OPT_ACT_3_SG
        Cow::Borrowed(""), // OPT_ACT_3_DU
        Cow::Borrowed(""), // OPT_ACT_3_PL
        Cow::Borrowed(""), // OPT_MID_1_SG
        Cow::Borrowed(""), // OPT_MID_1_DU
        Cow::Borrowed(""), // OPT_MID_1_PL
        Cow::Borrowed(""), // OPT_MID_2_SG
        Cow::Borrowed(""), // OPT_MID_2_DU
        Cow::Borrowed(""), // OPT_MID_2_PL
        Cow::Borrowed(""), // OPT_MID_3_SG
        Cow::Borrowed(""), // OPT_MID_3_DU
        Cow::Borrowed(""), // OPT_MID_3_PL
        Cow::Borrowed(""), // OPT_PASS_1_SG
        Cow::Borrowed(""), // OPT_PASS_1_DU
        Cow::Borrowed(""), // OPT_PASS_1_PL
        Cow::Borrowed(""), // OPT_PASS_2_SG
        Cow::Borrowed(""), // OPT_PASS_2_DU
        Cow::Borrowed(""), // OPT_PASS_2_PL
        Cow::Borrowed(""), // OPT_PASS_3_SG
        Cow::Borrowed(""), // OPT_PASS_3_DU
        Cow::Borrowed(""), // OPT_PASS_3_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_2_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_2_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_2_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_3_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_3_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_ACT_3_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_2_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_2_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_2_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_3_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_3_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_MID_3_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_2_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_2_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_2_PL
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_3_SG
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_3_DU
        Cow::Borrowed(""), // PRESENT_IMPERATIVE_PASS_3_PL
        Cow::Borrowed(""), // IMPERFECT_ACT_1_SG
        Cow::Borrowed(""), // IMPERFECT_ACT_1_DU
        Cow::Borrowed(""), // IMPERFECT_ACT_1_PL
        Cow::Borrowed(""), // IMPERFECT_ACT_2_SG
        Cow::Borrowed(""), // IMPERFECT_ACT_2_DU
        Cow::Borrowed(""), // IMPERFECT_ACT_2_PL
        Cow::Borrowed(""), // IMPERFECT_ACT_3_SG
        Cow::Borrowed(""), // IMPERFECT_ACT_3_DU
        Cow::Borrowed(""), // IMPERFECT_ACT_3_PL
        Cow::Borrowed(""), // IMPERFECT_MID_1_SG
        Cow::Borrowed(""), // IMPERFECT_MID_1_DU
        Cow::Borrowed(""), // IMPERFECT_MID_1_PL
        Cow::Borrowed(""), // IMPERFECT_MID_2_SG
        Cow::Borrowed(""), // IMPERFECT_MID_2_DU
        Cow::Borrowed(""), // IMPERFECT_MID_2_PL
        Cow::Borrowed(""), // IMPERFECT_MID_3_SG
        Cow::Borrowed(""), // IMPERFECT_MID_3_DU
        Cow::Borrowed(""), // IMPERFECT_MID_3_PL
        Cow::Borrowed(""), // IMPERFECT_PASS_1_SG
        Cow::Borrowed(""), // IMPERFECT_PASS_1_DU
        Cow::Borrowed(""), // IMPERFECT_PASS_1_PL
        Cow::Borrowed(""), // IMPERFECT_PASS_2_SG
        Cow::Borrowed(""), // IMPERFECT_PASS_2_DU
        Cow::Borrowed(""), // IMPERFECT_PASS_2_PL
        Cow::Borrowed(""), // IMPERFECT_PASS_3_SG
        Cow::Borrowed(""), // IMPERFECT_PASS_3_DU
        Cow::Borrowed(""), // IMPERFECT_PASS_3_PL
        Cow::Borrowed(""), // FUTURE_IND_ACT_1_SG
        Cow::Borrowed(""), // FUTURE_IND_ACT_1_DU
        Cow::Borrowed(""), // FUTURE_IND_ACT_1_PL
        Cow::Borrowed(""), // FUTURE_IND_ACT_2_SG
        Cow::Borrowed(""), // FUTURE_IND_ACT_2_DU
        Cow::Borrowed(""), // FUTURE_IND_ACT_2_PL
        Cow::Borrowed(""), // FUTURE_IND_ACT_3_SG
        Cow::Borrowed(""), // FUTURE_IND_ACT_3_DU
        Cow::Borrowed(""), // FUTURE_IND_ACT_3_PL
        Cow::Borrowed(""), // FUTURE_IND_MID_1_SG
        Cow::Borrowed(""), // FUTURE_IND_MID_1_DU
        Cow::Borrowed(""), // FUTURE_IND_MID_1_PL
        Cow::Borrowed(""), // FUTURE_IND_MID_2_SG
        Cow::Borrowed(""), // FUTURE_IND_MID_2_DU
        Cow::Borrowed(""), // FUTURE_IND_MID_2_PL
        Cow::Borrowed(""), // FUTURE_IND_MID_3_SG
        Cow::Borrowed(""), // FUTURE_IND_MID_3_DU
        Cow::Borrowed(""), // FUTURE_IND_MID_3_PL
        Cow::Borrowed(""), // FUTURE_IND_PASS_1_SG
        Cow::Borrowed(""), // FUTURE_IND_PASS_1_DU
        Cow::Borrowed(""), // FUTURE_IND_PASS_1_PL
        Cow::Borrowed(""), // FUTURE_IND_PASS_2_SG
        Cow::Borrowed(""), // FUTURE_IND_PASS_2_DU
        Cow::Borrowed(""), // FUTURE_IND_PASS_2_PL
        Cow::Borrowed(""), // FUTURE_IND_PASS_3_SG
        Cow::Borrowed(""), // FUTURE_IND_PASS_3_DU
        Cow::Borrowed(""), // FUTURE_IND_PASS_3_PL
        Cow::Borrowed(""), // FUTURE_OPT_ACT_1_SG
        Cow::Borrowed(""), // FUTURE_OPT_ACT_1_DU
        Cow::Borrowed(""), // FUTURE_OPT_ACT_1_PL
        Cow::Borrowed(""), // FUTURE_OPT_ACT_2_SG
        Cow::Borrowed(""), // FUTURE_OPT_ACT_2_DU
        Cow::Borrowed(""), // FUTURE_OPT_ACT_2_PL
        Cow::Borrowed(""), // FUTURE_OPT_ACT_3_SG
        Cow::Borrowed(""), // FUTURE_OPT_ACT_3_DU
        Cow::Borrowed(""), // FUTURE_OPT_ACT_3_PL
        Cow::Borrowed(""), // FUTURE_OPT_MID_1_SG
        Cow::Borrowed(""), // FUTURE_OPT_MID_1_DU
        Cow::Borrowed(""), // FUTURE_OPT_MID_1_PL
        Cow::Borrowed(""), // FUTURE_OPT_MID_2_SG
        Cow::Borrowed(""), // FUTURE_OPT_MID_2_DU
        Cow::Borrowed(""), // FUTURE_OPT_MID_2_PL
        Cow::Borrowed(""), // FUTURE_OPT_MID_3_SG
        Cow::Borrowed(""), // FUTURE_OPT_MID_3_DU
        Cow::Borrowed(""), // FUTURE_OPT_MID_3_PL
        Cow::Borrowed(""), // FUTURE_OPT_PASS_1_SG
        Cow::Borrowed(""), // FUTURE_OPT_PASS_1_DU
        Cow::Borrowed(""), // FUTURE_OPT_PASS_1_PL
        Cow::Borrowed(""), // FUTURE_OPT_PASS_2_SG
        Cow::Borrowed(""), // FUTURE_OPT_PASS_2_DU
        Cow::Borrowed(""), // FUTURE_OPT_PASS_2_PL
        Cow::Borrowed(""), // FUTURE_OPT_PASS_3_SG
        Cow::Borrowed(""), // FUTURE_OPT_PASS_3_DU
        Cow::Borrowed(""), // FUTURE_OPT_PASS_3_PL
        Cow::Borrowed(""), // AORIST_IND_ACT_1_SG
        Cow::Borrowed(""), // AORIST_IND_ACT_1_DU
        Cow::Borrowed(""), // AORIST_IND_ACT_1_PL
        Cow::Borrowed(""), // AORIST_IND_ACT_2_SG
        Cow::Borrowed(""), // AORIST_IND_ACT_2_DU
        Cow::Borrowed(""), // AORIST_IND_ACT_2_PL
        Cow::Borrowed(""), // AORIST_IND_ACT_3_SG
        Cow::Borrowed(""), // AORIST_IND_ACT_3_DU
        Cow::Borrowed(""), // AORIST_IND_ACT_3_PL
        Cow::Borrowed(""), // AORIST_IND_MID_1_SG
        Cow::Borrowed(""), // AORIST_IND_MID_1_DU
        Cow::Borrowed(""), // AORIST_IND_MID_1_PL
        Cow::Borrowed(""), // AORIST_IND_MID_2_SG
        Cow::Borrowed(""), // AORIST_IND_MID_2_DU
        Cow::Borrowed(""), // AORIST_IND_MID_2_PL
        Cow::Borrowed(""), // AORIST_IND_MID_3_SG
        Cow::Borrowed(""), // AORIST_IND_MID_3_DU
        Cow::Borrowed(""), // AORIST_IND_MID_3_PL
        Cow::Borrowed(""), // AORIST_IND_PASS_1_SG
        Cow::Borrowed(""), // AORIST_IND_PASS_1_DU
        Cow::Borrowed(""), // AORIST_IND_PASS_1_PL
        Cow::Borrowed(""), // AORIST_IND_PASS_2_SG
        Cow::Borrowed(""), // AORIST_IND_PASS_2_DU
        Cow::Borrowed(""), // AORIST_IND_PASS_2_PL
        Cow::Borrowed(""), // AORIST_IND_PASS_3_SG
        Cow::Borrowed(""), // AORIST_IND_PASS_3_DU
        Cow::Borrowed(""), // AORIST_IND_PASS_3_PL
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_1_SG
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_1_DU
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_1_PL
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_2_SG
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_2_DU
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_2_PL
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_3_SG
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_3_DU
        Cow::Borrowed(""), // AORIST_SUBJ_ACT_3_PL
        Cow::Borrowed(""), // AORIST_SUBJ_MID_1_SG
        Cow::Borrowed(""), // AORIST_SUBJ_MID_1_DU
        Cow::Borrowed(""), // AORIST_SUBJ_MID_1_PL
        Cow::Borrowed(""), // AORIST_SUBJ_MID_2_SG
        Cow::Borrowed(""), // AORIST_SUBJ_MID_2_DU
        Cow::Borrowed(""), // AORIST_SUBJ_MID_2_PL
        Cow::Borrowed(""), // AORIST_SUBJ_MID_3_SG
        Cow::Borrowed(""), // AORIST_SUBJ_MID_3_DU
        Cow::Borrowed(""), // AORIST_SUBJ_MID_3_PL
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_1_SG
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_1_DU
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_1_PL
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_2_SG
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_2_DU
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_2_PL
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_3_SG
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_3_DU
        Cow::Borrowed(""), // AORIST_SUBJ_PASS_3_PL
        Cow::Borrowed(""), // AORIST_OPT_ACT_1_SG
        Cow::Borrowed(""), // AORIST_OPT_ACT_1_DU
        Cow::Borrowed(""), // AORIST_OPT_ACT_1_PL
        Cow::Borrowed(""), // AORIST_OPT_ACT_2_SG
        Cow::Borrowed(""), // AORIST_OPT_ACT_2_DU
        Cow::Borrowed(""), // AORIST_OPT_ACT_2_PL
        Cow::Borrowed(""), // AORIST_OPT_ACT_3_SG
        Cow::Borrowed(""), // AORIST_OPT_ACT_3_DU
        Cow::Borrowed(""), // AORIST_OPT_ACT_3_PL
        Cow::Borrowed(""), // AORIST_OPT_MID_1_SG
        Cow::Borrowed(""), // AORIST_OPT_MID_1_DU
        Cow::Borrowed(""), // AORIST_OPT_MID_1_PL
        Cow::Borrowed(""), // AORIST_OPT_MID_2_SG
        Cow::Borrowed(""), // AORIST_OPT_MID_2_DU
        Cow::Borrowed(""), // AORIST_OPT_MID_2_PL
        Cow::Borrowed(""), // AORIST_OPT_MID_3_SG
        Cow::Borrowed(""), // AORIST_OPT_MID_3_DU
        Cow::Borrowed(""), // AORIST_OPT_MID_3_PL
        Cow::Borrowed(""), // AORIST_OPT_PASS_1_SG
        Cow::Borrowed(""), // AORIST_OPT_PASS_1_DU
        Cow::Borrowed(""), // AORIST_OPT_PASS_1_PL
        Cow::Borrowed(""), // AORIST_OPT_PASS_2_SG
        Cow::Borrowed(""), // AORIST_OPT_PASS_2_DU
        Cow::Borrowed(""), // AORIST_OPT_PASS_2_PL
        Cow::Borrowed(""), // AORIST_OPT_PASS_3_SG
        Cow::Borrowed(""), // AORIST_OPT_PASS_3_DU
        Cow::Borrowed(""), // AORIST_OPT_PASS_3_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_2_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_2_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_2_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_3_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_3_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_ACT_3_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_2_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_2_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_2_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_3_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_3_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_MID_3_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_2_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_2_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_2_PL
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_3_SG
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_3_DU
        Cow::Borrowed(""), // AORIST_IMPERATIVE_PASS_3_PL
        Cow::Borrowed(""), // PERFECT_IND_ACT_1_SG
        Cow::Borrowed(""), // PERFECT_IND_ACT_1_DU
        Cow::Borrowed(""), // PERFECT_IND_ACT_1_PL
        Cow::Borrowed(""), // PERFECT_IND_ACT_2_SG
        Cow::Borrowed(""), // PERFECT_IND_ACT_2_DU
        Cow::Borrowed(""), // PERFECT_IND_ACT_2_PL
        Cow::Borrowed(""), // PERFECT_IND_ACT_3_SG
        Cow::Borrowed(""), // PERFECT_IND_ACT_3_DU
        Cow::Borrowed(""), // PERFECT_IND_ACT_3_PL
        Cow::Borrowed(""), // PERFECT_IND_MID_1_SG
        Cow::Borrowed(""), // PERFECT_IND_MID_1_DU
        Cow::Borrowed(""), // PERFECT_IND_MID_1_PL
        Cow::Borrowed(""), // PERFECT_IND_MID_2_SG
        Cow::Borrowed(""), // PERFECT_IND_MID_2_DU
        Cow::Borrowed(""), // PERFECT_IND_MID_2_PL
        Cow::Borrowed(""), // PERFECT_IND_MID_3_SG
        Cow::Borrowed(""), // PERFECT_IND_MID_3_DU
        Cow::Borrowed(""), // PERFECT_IND_MID_3_PL
        Cow::Borrowed(""), // PERFECT_IND_PASS_1_SG
        Cow::Borrowed(""), // PERFECT_IND_PASS_1_DU
        Cow::Borrowed(""), // PERFECT_IND_PASS_1_PL
        Cow::Borrowed(""), // PERFECT_IND_PASS_2_SG
        Cow::Borrowed(""), // PERFECT_IND_PASS_2_DU
        Cow::Borrowed(""), // PERFECT_IND_PASS_2_PL
        Cow::Borrowed(""), // PERFECT_IND_PASS_3_SG
        Cow::Borrowed(""), // PERFECT_IND_PASS_3_DU
        Cow::Borrowed(""), // PERFECT_IND_PASS_3_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_1_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_1_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_1_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_2_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_2_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_2_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_3_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_3_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_ACT_3_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_1_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_1_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_1_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_2_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_2_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_2_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_3_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_3_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_MID_3_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_1_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_1_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_1_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_2_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_2_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_2_PL
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_3_SG
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_3_DU
        Cow::Borrowed(""), // PERFECT_SUBJ_PASS_3_PL
        Cow::Borrowed(""), // PERFECT_OPT_ACT_1_SG
        Cow::Borrowed(""), // PERFECT_OPT_ACT_1_DU
        Cow::Borrowed(""), // PERFECT_OPT_ACT_1_PL
        Cow::Borrowed(""), // PERFECT_OPT_ACT_2_SG
        Cow::Borrowed(""), // PERFECT_OPT_ACT_2_DU
        Cow::Borrowed(""), // PERFECT_OPT_ACT_2_PL
        Cow::Borrowed(""), // PERFECT_OPT_ACT_3_SG
        Cow::Borrowed(""), // PERFECT_OPT_ACT_3_DU
        Cow::Borrowed(""), // PERFECT_OPT_ACT_3_PL
        Cow::Borrowed(""), // PERFECT_OPT_MID_1_SG
        Cow::Borrowed(""), // PERFECT_OPT_MID_1_DU
        Cow::Borrowed(""), // PERFECT_OPT_MID_1_PL
        Cow::Borrowed(""), // PERFECT_OPT_MID_2_SG
        Cow::Borrowed(""), // PERFECT_OPT_MID_2_DU
        Cow::Borrowed(""), // PERFECT_OPT_MID_2_PL
        Cow::Borrowed(""), // PERFECT_OPT_MID_3_SG
        Cow::Borrowed(""), // PERFECT_OPT_MID_3_DU
        Cow::Borrowed(""), // PERFECT_OPT_MID_3_PL
        Cow::Borrowed(""), // PERFECT_OPT_PASS_1_SG
        Cow::Borrowed(""), // PERFECT_OPT_PASS_1_DU
        Cow::Borrowed(""), // PERFECT_OPT_PASS_1_PL
        Cow::Borrowed(""), // PERFECT_OPT_PASS_2_SG
        Cow::Borrowed(""), // PERFECT_OPT_PASS_2_DU
        Cow::Borrowed(""), // PERFECT_OPT_PASS_2_PL
        Cow::Borrowed(""), // PERFECT_OPT_PASS_3_SG
        Cow::Borrowed(""), // PERFECT_OPT_PASS_3_DU
        Cow::Borrowed(""), // PERFECT_OPT_PASS_3_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_2_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_2_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_2_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_3_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_3_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_ACT_3_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_2_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_2_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_2_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_3_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_3_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_MID_3_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_2_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_2_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_2_PL
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_3_SG
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_3_DU
        Cow::Borrowed(""), // PERFECT_IMPERATIVE_PASS_3_PL
        Cow::Borrowed(""), // PLUPERFECT_ACT_1_SG
        Cow::Borrowed(""), // PLUPERFECT_ACT_1_DU
        Cow::Borrowed(""), // PLUPERFECT_ACT_1_PL
        Cow::Borrowed(""), // PLUPERFECT_ACT_2_SG
        Cow::Borrowed(""), // PLUPERFECT_ACT_2_DU
        Cow::Borrowed(""), // PLUPERFECT_ACT_2_PL
        Cow::Borrowed(""), // PLUPERFECT_ACT_3_SG
        Cow::Borrowed(""), // PLUPERFECT_ACT_3_DU
        Cow::Borrowed(""), // PLUPERFECT_ACT_3_PL
        Cow::Borrowed(""), // PLUPERFECT_MID_1_SG
        Cow::Borrowed(""), // PLUPERFECT_MID_1_DU
        Cow::Borrowed(""), // PLUPERFECT_MID_1_PL
        Cow::Borrowed(""), // PLUPERFECT_MID_2_SG
        Cow::Borrowed(""), // PLUPERFECT_MID_2_DU
        Cow::Borrowed(""), // PLUPERFECT_MID_2_PL
        Cow::Borrowed(""), // PLUPERFECT_MID_3_SG
        Cow::Borrowed(""), // PLUPERFECT_MID_3_DU
        Cow::Borrowed(""), // PLUPERFECT_MID_3_PL
        Cow::Borrowed(""), // PLUPERFECT_PASS_1_SG
        Cow::Borrowed(""), // PLUPERFECT_PASS_1_DU
        Cow::Borrowed(""), // PLUPERFECT_PASS_1_PL
        Cow::Borrowed(""), // PLUPERFECT_PASS_2_SG
        Cow::Borrowed(""), // PLUPERFECT_PASS_2_DU
        Cow::Borrowed(""), // PLUPERFECT_PASS_2_PL
        Cow::Borrowed(""), // PLUPERFECT_PASS_3_SG
        Cow::Borrowed(""), // PLUPERFECT_PASS_3_DU
        Cow::Borrowed(""), // PLUPERFECT_PASS_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_ACT_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_MID_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_IND_PASS_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_ACT_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_MID_3_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_1_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_1_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_1_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_2_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_2_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_2_PL
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_3_SG
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_3_DU
        Cow::Borrowed(""), // FUTURE_PERFECT_OPT_PASS_3_PL
        Cow::Borrowed(""), // INFINITIVE_PRES_ACT
        Cow::Borrowed(""), // INFINITIVE_PRES_MID
        Cow::Borrowed(""), // INFINITIVE_PRES_PASS
        Cow::Borrowed(""), // INFINITIVE_FUT_ACT
        Cow::Borrowed(""), // INFINITIVE_FUT_MID
        Cow::Borrowed(""), // INFINITIVE_FUT_PASS
        Cow::Borrowed(""), // INFINITIVE_AOR_ACT
        Cow::Borrowed(""), // INFINITIVE_AOR_MID
        Cow::Borrowed(""), // INFINITIVE_AOR_PASS
        Cow::Borrowed(""), // INFINITIVE_PERF_ACT
        Cow::Borrowed(""), // INFINITIVE_PERF_MID
        Cow::Borrowed(""), // INFINITIVE_PERF_PASS
        Cow::Borrowed(""), // INFINITIVE_FUTP_ACT
        Cow::Borrowed(""), // INFINITIVE_FUTP_MID
        Cow::Borrowed(""), // INFINITIVE_FUTP_PASS
        Cow::Borrowed(""), // PARTICIPLE_PRES_ACT
        Cow::Borrowed(""), // PARTICIPLE_PRES_MID
        Cow::Borrowed(""), // PARTICIPLE_PRES_PASS
        Cow::Borrowed(""), // PARTICIPLE_FUT_ACT
        Cow::Borrowed(""), // PARTICIPLE_FUT_MID
        Cow::Borrowed(""), // PARTICIPLE_FUT_PASS
        Cow::Borrowed(""), // PARTICIPLE_AOR_ACT
        Cow::Borrowed(""), // PARTICIPLE_AOR_MID
        Cow::Borrowed(""), // PARTICIPLE_AOR_PASS
        Cow::Borrowed(""), // PARTICIPLE_PERF_ACT
        Cow::Borrowed(""), // PARTICIPLE_PERF_MID
        Cow::Borrowed(""), // PARTICIPLE_PERF_PASS
        Cow::Borrowed(""), // PARTICIPLE_FUTP_ACT
        Cow::Borrowed(""), // PARTICIPLE_FUTP_MID
        Cow::Borrowed(""), // PARTICIPLE_FUTP_PASS
    ]),
    // How an inseparable prefix meets the rest's form, by the form's first
    // letter: what the two become.
    junctions: Cow::Borrowed(&[
        (
            Cow::Borrowed("αμφι"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἀμφε"),
        ), // αμφι + ἐ → ἀμφε
        (
            Cow::Borrowed("αν"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἀνᾰ"),
        ), // αν + ἀ → ἀνᾰ
        (
            Cow::Borrowed("ανα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἀνε"),
        ), // ανα + ἐ → ἀνε
        (
            Cow::Borrowed("αντ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἀντᾰ"),
        ), // αντ + ἀ → ἀντᾰ
        (
            Cow::Borrowed("αντι"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἀντε"),
        ), // αντι + ἐ → ἀντε
        (
            Cow::Borrowed("απ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἀπᾰ"),
        ), // απ + ἀ → ἀπᾰ
        (
            Cow::Borrowed("απο"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἀπε"),
        ), // απο + ἐ → ἀπε
        (
            Cow::Borrowed("αφ"),
            Cow::Borrowed("ἱ"),
            Cow::Borrowed("ἀφῑ"),
        ), // αφ + ἱ → ἀφῑ
        (
            Cow::Borrowed("δι"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("δῐᾰ"),
        ), // δι + ἀ → δῐᾰ
        (
            Cow::Borrowed("δια"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("δῐε"),
        ), // δια + ἐ → δῐε
        (
            Cow::Borrowed("εγ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐνε"),
        ), // εγ + ἐ → ἐνε
        (
            Cow::Borrowed("εισ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("εἰσε"),
        ), // εισ + ἐ → εἰσε
        (
            Cow::Borrowed("εκ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐξε"),
        ), // εκ + ἐ → ἐξε
        (
            Cow::Borrowed("εμ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐνε"),
        ), // εμ + ἐ → ἐνε
        (
            Cow::Borrowed("εν"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἐνᾰ"),
        ), // εν + ἀ → ἐνᾰ
        (
            Cow::Borrowed("εν"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐνε"),
        ), // εν + ἐ → ἐνε
        (
            Cow::Borrowed("εξ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἐξᾰ"),
        ), // εξ + ἀ → ἐξᾰ
        (
            Cow::Borrowed("εξ"),
            Cow::Borrowed("ἱ"),
            Cow::Borrowed("ἐξῑ"),
        ), // εξ + ἱ → ἐξῑ
        (
            Cow::Borrowed("επ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἐπᾰ"),
        ), // επ + ἀ → ἐπᾰ
        (
            Cow::Borrowed("επι"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐπε"),
        ), // επι + ἐ → ἐπε
        (
            Cow::Borrowed("επισ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐπεσ"),
        ), // επισ + ἐ → ἐπεσ
        (
            Cow::Borrowed("εσ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐσε"),
        ), // εσ + ἐ → ἐσε
        (
            Cow::Borrowed("κατ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("κᾰτᾰ"),
        ), // κατ + ἀ → κᾰτᾰ
        (
            Cow::Borrowed("κατα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("κᾰτε"),
        ), // κατα + ἐ → κᾰτε
        (
            Cow::Borrowed("μετα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("μετε"),
        ), // μετα + ἐ → μετε
        (
            Cow::Borrowed("ξυμ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ξῠνε"),
        ), // ξυμ + ἐ → ξῠνε
        (
            Cow::Borrowed("ξυν"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ξῠνᾰ"),
        ), // ξυν + ἀ → ξῠνᾰ
        (
            Cow::Borrowed("παρ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("πᾰρᾰ"),
        ), // παρ + ἀ → πᾰρᾰ
        (
            Cow::Borrowed("παρα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("πᾰρε"),
        ), // παρα + ἐ → πᾰρε
        (
            Cow::Borrowed("περι"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("περῐε"),
        ), // περι + ἐ → περῐε
        (
            Cow::Borrowed("προ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("προε"),
        ), // προ + ἐ → προε
        (
            Cow::Borrowed("προκατα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("προκᾰτε"),
        ), // προκατα + ἐ → προκᾰτε
        (
            Cow::Borrowed("προσ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("προσε"),
        ), // προσ + ἐ → προσε
        (
            Cow::Borrowed("συ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συ + ἐ → σῠνε
        (
            Cow::Borrowed("συγ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συγ + ἐ → σῠνε
        (
            Cow::Borrowed("συμ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συμ + ἐ → σῠνε
        (
            Cow::Borrowed("συν"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("σῠνᾰ"),
        ), // συν + ἀ → σῠνᾰ
        (
            Cow::Borrowed("συν"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συν + ἐ → σῠνε
        (
            Cow::Borrowed("συρ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συρ + ἐ → σῠνε
        (
            Cow::Borrowed("υπ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ὑπᾰ"),
        ), // υπ + ἀ → ὑπᾰ
        (
            Cow::Borrowed("υπερ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ὑπερε"),
        ), // υπερ + ἐ → ὑπερε
        (
            Cow::Borrowed("υπο"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ὑπε"),
        ), // υπο + ἐ → ὑπε
    ]),
};
