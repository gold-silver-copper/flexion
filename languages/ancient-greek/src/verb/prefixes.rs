//! Prefixes words inflect behind. A word that begins with one inflects as the
//! rest of it does: a separable prefix goes where the cell puts it (`Before`
//! the rest, written together, or `After` it, as a word of its own); an
//! inseparable one stays in front, takes off the front of the rest's form
//! what the cell says, and meets it as `junctions` says. How likely a word is to do either is how many of the
//! dictionary's words with its prefix do.

use flexion::Placement::*;
use flexion::{Prefix, PrefixCounts, Prefixes, Separation};
use std::borrow::Cow;

/// 47 prefixes and 171 words that go against most with theirs.
pub(super) const PREFIXES: Prefixes<'static> = Prefixes {
    prefixes: Cow::Borrowed(&[
        Prefix {
            letters: Cow::Borrowed("αμφι"),
            counts: flexion::valid!(PrefixCounts::new(0, 10, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("αν"),
            counts: flexion::valid!(PrefixCounts::new(0, 17, 22)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("ανα"),
            counts: flexion::valid!(PrefixCounts::new(0, 51, 57)),
        },
        Prefix {
            letters: Cow::Borrowed("αντ"),
            counts: flexion::valid!(PrefixCounts::new(0, 13, 14)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("αντι"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 13)),
        },
        Prefix {
            letters: Cow::Borrowed("απ"),
            counts: flexion::valid!(PrefixCounts::new(0, 26, 34)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("απο"),
            counts: flexion::valid!(PrefixCounts::new(0, 56, 59)),
        },
        Prefix {
            letters: Cow::Borrowed("αφ"),
            counts: flexion::valid!(PrefixCounts::new(0, 6, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("δι"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 16)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("δια"),
            counts: flexion::valid!(PrefixCounts::new(0, 46, 56)),
        },
        Prefix {
            letters: Cow::Borrowed("εγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 16)),
        },
        Prefix {
            letters: Cow::Borrowed("εισ"),
            counts: flexion::valid!(PrefixCounts::new(0, 10, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("εκ"),
            counts: flexion::valid!(PrefixCounts::new(0, 48, 51)),
        },
        Prefix {
            letters: Cow::Borrowed("εμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 18, 21)),
        },
        Prefix {
            letters: Cow::Borrowed("εν"),
            counts: flexion::valid!(PrefixCounts::new(0, 29, 35)),
        },
        Prefix {
            letters: Cow::Borrowed("εξ"),
            counts: flexion::valid!(PrefixCounts::new(0, 28, 33)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("επ"),
            counts: flexion::valid!(PrefixCounts::new(0, 31, 40)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("επι"),
            counts: flexion::valid!(PrefixCounts::new(0, 67, 77)),
        },
        Prefix {
            letters: Cow::Borrowed("εσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 4, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("εφ"),
            counts: flexion::valid!(PrefixCounts::new(0, 8, 12)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("καθ"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 15)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("κατ"),
            counts: flexion::valid!(PrefixCounts::new(0, 15, 21)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("κατα"),
            counts: flexion::valid!(PrefixCounts::new(0, 44, 54)),
        },
        Prefix {
            letters: Cow::Borrowed("μεθ"),
            counts: flexion::valid!(PrefixCounts::new(0, 1, 2)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("μετ"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 6)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("μετα"),
            counts: flexion::valid!(PrefixCounts::new(0, 14, 16)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυ"),
            counts: flexion::valid!(PrefixCounts::new(0, 4, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 9, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυν"),
            counts: flexion::valid!(PrefixCounts::new(0, 14, 18)),
        },
        Prefix {
            letters: Cow::Borrowed("ξυσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 1, 1)),
        },
        Prefix {
            letters: Cow::Borrowed("παρ"),
            counts: flexion::valid!(PrefixCounts::new(0, 13, 19)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("παρα"),
            counts: flexion::valid!(PrefixCounts::new(0, 22, 26)),
        },
        Prefix {
            letters: Cow::Borrowed("περι"),
            counts: flexion::valid!(PrefixCounts::new(0, 23, 29)),
        },
        Prefix {
            letters: Cow::Borrowed("προ"),
            counts: flexion::valid!(PrefixCounts::new(0, 53, 65)),
        },
        Prefix {
            letters: Cow::Borrowed("προσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 33, 38)),
        },
        Prefix {
            letters: Cow::Borrowed("συ"),
            counts: flexion::valid!(PrefixCounts::new(0, 14, 15)),
        },
        Prefix {
            letters: Cow::Borrowed("συγ"),
            counts: flexion::valid!(PrefixCounts::new(0, 12, 15)),
        },
        Prefix {
            letters: Cow::Borrowed("συλ"),
            counts: flexion::valid!(PrefixCounts::new(0, 1, 1)),
        },
        Prefix {
            letters: Cow::Borrowed("συμ"),
            counts: flexion::valid!(PrefixCounts::new(0, 18, 19)),
        },
        Prefix {
            letters: Cow::Borrowed("συν"),
            counts: flexion::valid!(PrefixCounts::new(0, 33, 33)),
        },
        Prefix {
            letters: Cow::Borrowed("συρ"),
            counts: flexion::valid!(PrefixCounts::new(0, 1, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("συσ"),
            counts: flexion::valid!(PrefixCounts::new(0, 1, 1)),
        },
        Prefix {
            letters: Cow::Borrowed("υπ"),
            counts: flexion::valid!(PrefixCounts::new(0, 11, 11)).before_vowel(),
        },
        Prefix {
            letters: Cow::Borrowed("υπερ"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("υπο"),
            counts: flexion::valid!(PrefixCounts::new(0, 25, 28)),
        },
        Prefix {
            letters: Cow::Borrowed("υφ"),
            counts: flexion::valid!(PrefixCounts::new(0, 2, 4)).before_vowel(),
        },
    ]),
    listed: Cow::Borrowed(&[
        (Cow::Borrowed("αναβοαω"), Separation::Neither),
        (Cow::Borrowed("αναγκαζω"), Separation::Neither),
        (Cow::Borrowed("αναζω"), Separation::Neither),
        (Cow::Borrowed("αναινομαι"), Separation::Neither),
        (Cow::Borrowed("αναιρεω"), Separation::Neither),
        (Cow::Borrowed("ανακαλεω"), Separation::Neither),
        (Cow::Borrowed("αναλισκω"), Separation::Neither),
        (Cow::Borrowed("ανασσω"), Separation::Neither),
        (Cow::Borrowed("ανατρεχω"), Separation::Neither),
        (Cow::Borrowed("ανερχομαι"), Separation::Neither),
        (Cow::Borrowed("ανιστημι"), Separation::Neither),
        (Cow::Borrowed("αντεχω"), Separation::Neither),
        (Cow::Borrowed("αντικαθιστημι"), Separation::Neither),
        (Cow::Borrowed("αντιλεγω"), Separation::Neither),
        (Cow::Borrowed("απαγχονιζω"), Separation::Neither),
        (Cow::Borrowed("απανιστημι"), Separation::Neither),
        (Cow::Borrowed("απειλεω"), Separation::Neither),
        (Cow::Borrowed("απειμι"), Separation::Neither),
        (Cow::Borrowed("απελευθεροω"), Separation::Neither),
        (Cow::Borrowed("απεχω"), Separation::Neither),
        (Cow::Borrowed("απιστεω"), Separation::Neither),
        (Cow::Borrowed("αποζω"), Separation::Neither),
        (Cow::Borrowed("αποθραυω"), Separation::Neither),
        (Cow::Borrowed("απολεγω"), Separation::Neither),
        (Cow::Borrowed("απορεω"), Separation::Neither),
        (Cow::Borrowed("αφαιρεω"), Separation::Neither),
        (Cow::Borrowed("αφανιζω"), Separation::Neither),
        (Cow::Borrowed("αφιστημι"), Separation::Neither),
        (Cow::Borrowed("αφριζω"), Separation::Neither),
        (Cow::Borrowed("αφυσσω"), Separation::Neither),
        (Cow::Borrowed("διαβαινω"), Separation::Neither),
        (Cow::Borrowed("διαιρεω"), Separation::Neither),
        (Cow::Borrowed("διαιταω"), Separation::Neither),
        (Cow::Borrowed("διακονεω"), Separation::Neither),
        (Cow::Borrowed("διαλειπω"), Separation::Neither),
        (Cow::Borrowed("διαπερθω"), Separation::Neither),
        (Cow::Borrowed("διαρπαζω"), Separation::Neither),
        (Cow::Borrowed("διαρρεω"), Separation::Neither),
        (Cow::Borrowed("διασκοπεω"), Separation::Neither),
        (Cow::Borrowed("διασωζω"), Separation::Neither),
        (Cow::Borrowed("διαφερω"), Separation::Neither),
        (Cow::Borrowed("διαχεω"), Separation::Neither),
        (Cow::Borrowed("διηγεομαι"), Separation::Neither),
        (Cow::Borrowed("διιστημι"), Separation::Neither),
        (Cow::Borrowed("διωκω"), Separation::Neither),
        (Cow::Borrowed("εγγιζω"), Separation::Neither),
        (Cow::Borrowed("εγειρω"), Separation::Neither),
        (Cow::Borrowed("εγκαθιστημι"), Separation::Neither),
        (Cow::Borrowed("εγκαλεω"), Separation::Neither),
        (Cow::Borrowed("εγχειρεω"), Separation::Neither),
        (Cow::Borrowed("εκκαλεω"), Separation::Neither),
        (Cow::Borrowed("εκλυτροω"), Separation::Neither),
        (Cow::Borrowed("εκφερω"), Separation::Neither),
        (Cow::Borrowed("εμπηγνυμι"), Separation::Neither),
        (Cow::Borrowed("εμπιμπρημι"), Separation::Neither),
        (Cow::Borrowed("εμπολαω"), Separation::Neither),
        (Cow::Borrowed("εναιρω"), Separation::Neither),
        (Cow::Borrowed("εναντιοομαι"), Separation::Neither),
        (Cow::Borrowed("εναριζω"), Separation::Neither),
        (Cow::Borrowed("ενδεω"), Separation::Neither),
        (Cow::Borrowed("εννυμι"), Separation::Neither),
        (Cow::Borrowed("ενυπνιαζω"), Separation::Neither),
        (Cow::Borrowed("εξαγρεω"), Separation::Neither),
        (Cow::Borrowed("εξαιρεω"), Separation::Neither),
        (Cow::Borrowed("εξειμι"), Separation::Neither),
        (Cow::Borrowed("εξιστημι"), Separation::Neither),
        (Cow::Borrowed("εξοτρυνω"), Separation::Neither),
        (Cow::Borrowed("επαινεω"), Separation::Neither),
        (Cow::Borrowed("επαλθαινω"), Separation::Neither),
        (Cow::Borrowed("επειγω"), Separation::Neither),
        (Cow::Borrowed("επερχομαι"), Separation::Neither),
        (Cow::Borrowed("επεφνον"), Separation::Neither),
        (Cow::Borrowed("επεχω"), Separation::Neither),
        (Cow::Borrowed("επικαλεω"), Separation::Neither),
        (Cow::Borrowed("επιληθω"), Separation::Neither),
        (Cow::Borrowed("επιμειδαω"), Separation::Neither),
        (Cow::Borrowed("επισευω"), Separation::Neither),
        (Cow::Borrowed("επισκοπεω"), Separation::Neither),
        (Cow::Borrowed("επισταμαι"), Separation::Neither),
        (Cow::Borrowed("επιτιθημι"), Separation::Neither),
        (Cow::Borrowed("επιτρεχω"), Separation::Neither),
        (Cow::Borrowed("επιφαινω"), Separation::Neither),
        (Cow::Borrowed("επιφερω"), Separation::Neither),
        (Cow::Borrowed("επομαι"), Separation::Neither),
        (Cow::Borrowed("επορον"), Separation::Neither),
        (Cow::Borrowed("επουλοω"), Separation::Neither),
        (Cow::Borrowed("εσθιω"), Separation::Neither),
        (Cow::Borrowed("εστιαω"), Separation::Neither),
        (Cow::Borrowed("εφαγον"), Separation::Neither),
        (Cow::Borrowed("εφεπω"), Separation::Neither),
        (Cow::Borrowed("εφιστημι"), Separation::Neither),
        (Cow::Borrowed("εφοραω"), Separation::Neither),
        (Cow::Borrowed("καθαπτω"), Separation::Inseparable),
        (Cow::Borrowed("καθεζομαι"), Separation::Inseparable),
        (Cow::Borrowed("καθελκω"), Separation::Inseparable),
        (Cow::Borrowed("καθευδω"), Separation::Inseparable),
        (Cow::Borrowed("καθιδρυω"), Separation::Inseparable),
        (Cow::Borrowed("καθιζανω"), Separation::Inseparable),
        (Cow::Borrowed("καθιημι"), Separation::Inseparable),
        (Cow::Borrowed("καταβαινω"), Separation::Neither),
        (Cow::Borrowed("καταβοαω"), Separation::Neither),
        (Cow::Borrowed("καταδυω"), Separation::Neither),
        (Cow::Borrowed("καταθνησκω"), Separation::Neither),
        (Cow::Borrowed("κατακαλεω"), Separation::Neither),
        (Cow::Borrowed("καταμυω"), Separation::Neither),
        (Cow::Borrowed("καταπαιδεραστεω"), Separation::Neither),
        (Cow::Borrowed("κατατιθημι"), Separation::Neither),
        (Cow::Borrowed("κατατρεχω"), Separation::Neither),
        (Cow::Borrowed("καταχραομαι"), Separation::Neither),
        (Cow::Borrowed("κατειμι"), Separation::Neither),
        (Cow::Borrowed("κατειργω"), Separation::Neither),
        (Cow::Borrowed("κατερχομαι"), Separation::Neither),
        (Cow::Borrowed("κατεχω"), Separation::Neither),
        (Cow::Borrowed("κατηχιζω"), Separation::Neither),
        (Cow::Borrowed("κατοικοφθορεω"), Separation::Neither),
        (Cow::Borrowed("μεθαλλομαι"), Separation::Inseparable),
        (Cow::Borrowed("μετακαλεω"), Separation::Neither),
        (Cow::Borrowed("μεταφερω"), Separation::Neither),
        (Cow::Borrowed("μετεχω"), Separation::Neither),
        (Cow::Borrowed("ξυλλαμβανω"), Separation::Neither),
        (Cow::Borrowed("ξυμμενω"), Separation::Neither),
        (Cow::Borrowed("ξυμφερω"), Separation::Neither),
        (Cow::Borrowed("ξυναιρεω"), Separation::Neither),
        (Cow::Borrowed("ξυνερχομαι"), Separation::Neither),
        (Cow::Borrowed("ξυνετεω"), Separation::Neither),
        (Cow::Borrowed("ξυνιστημι"), Separation::Neither),
        (Cow::Borrowed("ξυρεω"), Separation::Neither),
        (Cow::Borrowed("παραβαινω"), Separation::Neither),
        (Cow::Borrowed("παραινεω"), Separation::Neither),
        (Cow::Borrowed("παρακαλεω"), Separation::Neither),
        (Cow::Borrowed("παρακελευομαι"), Separation::Neither),
        (Cow::Borrowed("παρατιθημι"), Separation::Neither),
        (Cow::Borrowed("παρηγορεω"), Separation::Neither),
        (Cow::Borrowed("παριστανω"), Separation::Neither),
        (Cow::Borrowed("παριστημι"), Separation::Neither),
        (Cow::Borrowed("παροραω"), Separation::Neither),
        (Cow::Borrowed("παρουσιαζω"), Separation::Neither),
        (Cow::Borrowed("περιιστημι"), Separation::Neither),
        (Cow::Borrowed("περιοραω"), Separation::Neither),
        (Cow::Borrowed("περισκοπεω"), Separation::Neither),
        (Cow::Borrowed("περισσευω"), Separation::Neither),
        (Cow::Borrowed("περιτειχιζω"), Separation::Neither),
        (Cow::Borrowed("περιτρεχω"), Separation::Neither),
        (Cow::Borrowed("προαγορευω"), Separation::Neither),
        (Cow::Borrowed("προειμι"), Separation::Neither),
        (Cow::Borrowed("προερχομαι"), Separation::Neither),
        (Cow::Borrowed("προκαλεω"), Separation::Neither),
        (Cow::Borrowed("προκαταλαμβανω"), Separation::Neither),
        (Cow::Borrowed("προκαταπονεω"), Separation::Neither),
        (Cow::Borrowed("προκειμαι"), Separation::Neither),
        (Cow::Borrowed("προμηθεομαι"), Separation::Neither),
        (Cow::Borrowed("προοραω"), Separation::Neither),
        (Cow::Borrowed("προσκαλεω"), Separation::Neither),
        (Cow::Borrowed("προσκυνεω"), Separation::Neither),
        (Cow::Borrowed("προσμειγνυμι"), Separation::Neither),
        (Cow::Borrowed("προσφωνεω"), Separation::Neither),
        (Cow::Borrowed("προσχωρεω"), Separation::Neither),
        (Cow::Borrowed("προτερεω"), Separation::Neither),
        (Cow::Borrowed("προυφειλω"), Separation::Neither),
        (Cow::Borrowed("προφητευω"), Separation::Neither),
        (Cow::Borrowed("συγκακουργεω"), Separation::Neither),
        (Cow::Borrowed("συγκαλεω"), Separation::Neither),
        (Cow::Borrowed("συγχρονιζω"), Separation::Neither),
        (Cow::Borrowed("συλαω"), Separation::Neither),
        (Cow::Borrowed("συμφερω"), Separation::Neither),
        (Cow::Borrowed("συρραπτω"), Separation::Inseparable),
        (Cow::Borrowed("υπολογιζομαι"), Separation::Neither),
        (Cow::Borrowed("υποστηριζω"), Separation::Neither),
        (Cow::Borrowed("υποφερω"), Separation::Neither),
        (Cow::Borrowed("υφαινω"), Separation::Inseparable),
        (Cow::Borrowed("υφηγεομαι"), Separation::Inseparable),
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
            Cow::Borrowed("δι"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐδῐ"),
        ), // δι + ἐ → ἐδῐ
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
            Cow::Borrowed("ἐξῐ"),
        ), // εξ + ἱ → ἐξῐ
        (
            Cow::Borrowed("επ"),
            Cow::Borrowed("ἀ"),
            Cow::Borrowed("ἐπᾰ"),
        ), // επ + ἀ → ἐπᾰ
        (
            Cow::Borrowed("επανα"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ἐπᾰνε"),
        ), // επανα + ἐ → ἐπᾰνε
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
            Cow::Borrowed("καθ"),
            Cow::Borrowed("ἱ"),
            Cow::Borrowed("κᾰθῑ"),
        ), // καθ + ἱ → κᾰθῑ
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
            Cow::Borrowed("ξυ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ξῠνε"),
        ), // ξυ + ἐ → ξῠνε
        (
            Cow::Borrowed("ξυγ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ξῠνε"),
        ), // ξυγ + ἐ → ξῠνε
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
            Cow::Borrowed("ξυν"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ξῠνε"),
        ), // ξυν + ἐ → ξῠνε
        (
            Cow::Borrowed("ξυσ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("ξῠνε"),
        ), // ξυσ + ἐ → ξῠνε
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
            Cow::Borrowed("συλ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συλ + ἐ → σῠνε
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
            Cow::Borrowed("συσ"),
            Cow::Borrowed("ἐ"),
            Cow::Borrowed("σῠνε"),
        ), // συσ + ἐ → σῠνε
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
