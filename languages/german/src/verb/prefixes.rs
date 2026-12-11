//! Prefixes words inflect behind. A word that begins with one inflects as the
//! rest of it does: a separable prefix goes where the cell puts it (`Before`
//! the rest, written together, or `After` it, as a word of its own); an
//! inseparable one stays in front, takes off the front of the rest's form
//! what the cell says, and meets it as `junctions` says. How likely a word is to do either is how many of the
//! dictionary's words with its prefix do.

use flexion::Placement::*;
use flexion::{Prefix, PrefixCounts, Prefixes, Separation};
use std::borrow::Cow;

/// 185 prefixes and 410 words that go against most with theirs.
pub(super) const PREFIXES: Prefixes<'static> = Prefixes {
    prefixes: Cow::Borrowed(&[
        Prefix {
            letters: Cow::Borrowed("ab"),
            counts: flexion::valid!(PrefixCounts::new(376, 13, 393)),
        },
        Prefix {
            letters: Cow::Borrowed("acht"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("al"),
            counts: flexion::valid!(PrefixCounts::new(0, 7, 12)),
        },
        Prefix {
            letters: Cow::Borrowed("an"),
            counts: flexion::valid!(PrefixCounts::new(272, 13, 289)),
        },
        Prefix {
            letters: Cow::Borrowed("aneinander"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("anheim"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("auf"),
            counts: flexion::valid!(PrefixCounts::new(251, 1, 253)),
        },
        Prefix {
            letters: Cow::Borrowed("aufeinander"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("aus"),
            counts: flexion::valid!(PrefixCounts::new(294, 1, 296)),
        },
        Prefix {
            letters: Cow::Borrowed("auseinander"),
            counts: flexion::valid!(PrefixCounts::new(11, 0, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("auß"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("be"),
            counts: flexion::valid!(PrefixCounts::new(0, 401, 438)),
        },
        Prefix {
            letters: Cow::Borrowed("bei"),
            counts: flexion::valid!(PrefixCounts::new(28, 1, 35)),
        },
        Prefix {
            letters: Cow::Borrowed("beiseite"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("bekannt"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("bereit"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("bey"),
            counts: flexion::valid!(PrefixCounts::new(9, 0, 12)),
        },
        Prefix {
            letters: Cow::Borrowed("bloß"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("breit"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("da"),
            counts: flexion::valid!(PrefixCounts::new(6, 2, 18)),
        },
        Prefix {
            letters: Cow::Borrowed("dabei"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("dafür"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("dagegen"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("daher"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("dahin"),
            counts: flexion::valid!(PrefixCounts::new(7, 0, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("daneben"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("dar"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 9)),
        },
        Prefix {
            letters: Cow::Borrowed("daran"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("darüber"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("davon"),
            counts: flexion::valid!(PrefixCounts::new(10, 0, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("dazu"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("dazwischen"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("de"),
            counts: flexion::valid!(PrefixCounts::new(0, 62, 74)),
        },
        Prefix {
            letters: Cow::Borrowed("des"),
            counts: flexion::valid!(PrefixCounts::new(0, 12, 12)),
        },
        Prefix {
            letters: Cow::Borrowed("dicht"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("dran"),
            counts: flexion::valid!(PrefixCounts::new(2, 1, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("drauf"),
            counts: flexion::valid!(PrefixCounts::new(10, 0, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("drauflos"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("drunter"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("drüber"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("durch"),
            counts: flexion::valid!(PrefixCounts::new(89, 13, 102)),
        },
        Prefix {
            letters: Cow::Borrowed("durcheinander"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("ein"),
            counts: flexion::valid!(PrefixCounts::new(246, 0, 249)),
        },
        Prefix {
            letters: Cow::Borrowed("einher"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("empor"),
            counts: flexion::valid!(PrefixCounts::new(11, 0, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("ent"),
            counts: flexion::valid!(PrefixCounts::new(0, 178, 184)),
        },
        Prefix {
            letters: Cow::Borrowed("entgegen"),
            counts: flexion::valid!(PrefixCounts::new(18, 0, 18)),
        },
        Prefix {
            letters: Cow::Borrowed("entzwei"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("er"),
            counts: flexion::valid!(PrefixCounts::new(0, 222, 231)),
        },
        Prefix {
            letters: Cow::Borrowed("falsch"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("fehl"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("feil"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("fern"),
            counts: flexion::valid!(PrefixCounts::new(7, 0, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("fertig"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("fest"),
            counts: flexion::valid!(PrefixCounts::new(29, 0, 30)),
        },
        Prefix {
            letters: Cow::Borrowed("fort"),
            counts: flexion::valid!(PrefixCounts::new(31, 0, 31)),
        },
        Prefix {
            letters: Cow::Borrowed("frei"),
            counts: flexion::valid!(PrefixCounts::new(15, 0, 15)),
        },
        Prefix {
            letters: Cow::Borrowed("fremd"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("ge"),
            counts: flexion::valid!(PrefixCounts::new(0, 53, 71)),
        },
        Prefix {
            letters: Cow::Borrowed("gegen"),
            counts: flexion::valid!(PrefixCounts::new(4, 1, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("gegenüber"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("gerade"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("gering"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("gesund"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("glatt"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("gleich"),
            counts: flexion::valid!(PrefixCounts::new(8, 0, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("groß"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("gut"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("heim"),
            counts: flexion::valid!(PrefixCounts::new(17, 0, 19)),
        },
        Prefix {
            letters: Cow::Borrowed("her"),
            counts: flexion::valid!(PrefixCounts::new(22, 1, 29)),
        },
        Prefix {
            letters: Cow::Borrowed("herab"),
            counts: flexion::valid!(PrefixCounts::new(11, 0, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("heran"),
            counts: flexion::valid!(PrefixCounts::new(14, 0, 14)),
        },
        Prefix {
            letters: Cow::Borrowed("herauf"),
            counts: flexion::valid!(PrefixCounts::new(11, 0, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("heraus"),
            counts: flexion::valid!(PrefixCounts::new(43, 0, 43)),
        },
        Prefix {
            letters: Cow::Borrowed("herbei"),
            counts: flexion::valid!(PrefixCounts::new(8, 0, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("herein"),
            counts: flexion::valid!(PrefixCounts::new(12, 0, 12)),
        },
        Prefix {
            letters: Cow::Borrowed("herum"),
            counts: flexion::valid!(PrefixCounts::new(44, 0, 45)),
        },
        Prefix {
            letters: Cow::Borrowed("herunter"),
            counts: flexion::valid!(PrefixCounts::new(25, 0, 25)),
        },
        Prefix {
            letters: Cow::Borrowed("hervor"),
            counts: flexion::valid!(PrefixCounts::new(12, 0, 12)),
        },
        Prefix {
            letters: Cow::Borrowed("hier"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("hierher"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("hin"),
            counts: flexion::valid!(PrefixCounts::new(41, 0, 45)),
        },
        Prefix {
            letters: Cow::Borrowed("hinab"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("hinauf"),
            counts: flexion::valid!(PrefixCounts::new(8, 0, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("hinaus"),
            counts: flexion::valid!(PrefixCounts::new(13, 0, 13)),
        },
        Prefix {
            letters: Cow::Borrowed("hinein"),
            counts: flexion::valid!(PrefixCounts::new(24, 0, 24)),
        },
        Prefix {
            letters: Cow::Borrowed("hint"),
            counts: flexion::valid!(PrefixCounts::new(0, 4, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("hintan"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("hinterher"),
            counts: flexion::valid!(PrefixCounts::new(7, 0, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("hinunter"),
            counts: flexion::valid!(PrefixCounts::new(11, 0, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("hinweg"),
            counts: flexion::valid!(PrefixCounts::new(10, 0, 10)),
        },
        Prefix {
            letters: Cow::Borrowed("hinzu"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("hoch"),
            counts: flexion::valid!(PrefixCounts::new(30, 0, 30)),
        },
        Prefix {
            letters: Cow::Borrowed("in"),
            counts: flexion::valid!(PrefixCounts::new(0, 53, 54)),
        },
        Prefix {
            letters: Cow::Borrowed("inne"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("irre"),
            counts: flexion::valid!(PrefixCounts::new(3, 1, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("kaputt"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("klar"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("klein"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("ko"),
            counts: flexion::valid!(PrefixCounts::new(0, 46, 58)),
        },
        Prefix {
            letters: Cow::Borrowed("kon"),
            counts: flexion::valid!(PrefixCounts::new(0, 38, 41)),
        },
        Prefix {
            letters: Cow::Borrowed("krank"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("kund"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("kurz"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("lang"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("leer"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("leicht"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("los"),
            counts: flexion::valid!(PrefixCounts::new(26, 0, 26)),
        },
        Prefix {
            letters: Cow::Borrowed("mass"),
            counts: flexion::valid!(PrefixCounts::new(2, 2, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("maß"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("miss"),
            counts: flexion::valid!(PrefixCounts::new(0, 16, 17)),
        },
        Prefix {
            letters: Cow::Borrowed("mit"),
            counts: flexion::valid!(PrefixCounts::new(43, 1, 45)),
        },
        Prefix {
            letters: Cow::Borrowed("miß"),
            counts: flexion::valid!(PrefixCounts::new(0, 15, 16)),
        },
        Prefix {
            letters: Cow::Borrowed("nach"),
            counts: flexion::valid!(PrefixCounts::new(85, 1, 86)),
        },
        Prefix {
            letters: Cow::Borrowed("nahe"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("nieder"),
            counts: flexion::valid!(PrefixCounts::new(33, 0, 33)),
        },
        Prefix {
            letters: Cow::Borrowed("näher"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("ob"),
            counts: flexion::valid!(PrefixCounts::new(0, 6, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("offen"),
            counts: flexion::valid!(PrefixCounts::new(5, 1, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("quer"),
            counts: flexion::valid!(PrefixCounts::new(6, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("ran"),
            counts: flexion::valid!(PrefixCounts::new(5, 3, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("rauf"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("raus"),
            counts: flexion::valid!(PrefixCounts::new(19, 0, 20)),
        },
        Prefix {
            letters: Cow::Borrowed("re"),
            counts: flexion::valid!(PrefixCounts::new(0, 70, 101)),
        },
        Prefix {
            letters: Cow::Borrowed("rein"),
            counts: flexion::valid!(PrefixCounts::new(19, 2, 22)),
        },
        Prefix {
            letters: Cow::Borrowed("richtig"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("rum"),
            counts: flexion::valid!(PrefixCounts::new(26, 1, 29)),
        },
        Prefix {
            letters: Cow::Borrowed("runter"),
            counts: flexion::valid!(PrefixCounts::new(20, 0, 20)),
        },
        Prefix {
            letters: Cow::Borrowed("rüber"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("rück"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("satt"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("schief"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 4)),
        },
        Prefix {
            letters: Cow::Borrowed("schlapp"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("schlecht"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("schwarz"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("schön"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("selig"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("sicher"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("statt"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("stehen"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("still"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("teil"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("theil"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("tief"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("tot"),
            counts: flexion::valid!(PrefixCounts::new(16, 0, 16)),
        },
        Prefix {
            letters: Cow::Borrowed("um"),
            counts: flexion::valid!(PrefixCounts::new(80, 34, 119)),
        },
        Prefix {
            letters: Cow::Borrowed("umher"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("unt"),
            counts: flexion::valid!(PrefixCounts::new(0, 0, 0)),
        },
        Prefix {
            letters: Cow::Borrowed("unter"),
            counts: flexion::valid!(PrefixCounts::new(17, 43, 60)),
        },
        Prefix {
            letters: Cow::Borrowed("ver"),
            counts: flexion::valid!(PrefixCounts::new(0, 595, 613)),
        },
        Prefix {
            letters: Cow::Borrowed("verab"),
            counts: flexion::valid!(PrefixCounts::new(0, 5, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("versch"),
            counts: flexion::valid!(PrefixCounts::new(0, 68, 69)),
        },
        Prefix {
            letters: Cow::Borrowed("vert"),
            counts: flexion::valid!(PrefixCounts::new(0, 25, 26)),
        },
        Prefix {
            letters: Cow::Borrowed("verun"),
            counts: flexion::valid!(PrefixCounts::new(0, 8, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("voll"),
            counts: flexion::valid!(PrefixCounts::new(10, 5, 15)),
        },
        Prefix {
            letters: Cow::Borrowed("vor"),
            counts: flexion::valid!(PrefixCounts::new(81, 1, 87)),
        },
        Prefix {
            letters: Cow::Borrowed("voran"),
            counts: flexion::valid!(PrefixCounts::new(8, 0, 9)),
        },
        Prefix {
            letters: Cow::Borrowed("voraus"),
            counts: flexion::valid!(PrefixCounts::new(13, 0, 13)),
        },
        Prefix {
            letters: Cow::Borrowed("vorbei"),
            counts: flexion::valid!(PrefixCounts::new(8, 0, 8)),
        },
        Prefix {
            letters: Cow::Borrowed("vorher"),
            counts: flexion::valid!(PrefixCounts::new(4, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("wach"),
            counts: flexion::valid!(PrefixCounts::new(5, 0, 6)),
        },
        Prefix {
            letters: Cow::Borrowed("weg"),
            counts: flexion::valid!(PrefixCounts::new(69, 0, 70)),
        },
        Prefix {
            letters: Cow::Borrowed("weich"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("weiter"),
            counts: flexion::valid!(PrefixCounts::new(25, 0, 25)),
        },
        Prefix {
            letters: Cow::Borrowed("wichtig"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("wid"),
            counts: flexion::valid!(PrefixCounts::new(0, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("wider"),
            counts: flexion::valid!(PrefixCounts::new(2, 9, 11)),
        },
        Prefix {
            letters: Cow::Borrowed("wieder"),
            counts: flexion::valid!(PrefixCounts::new(16, 2, 23)),
        },
        Prefix {
            letters: Cow::Borrowed("wohl"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("wund"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 5)),
        },
        Prefix {
            letters: Cow::Borrowed("zer"),
            counts: flexion::valid!(PrefixCounts::new(0, 97, 100)),
        },
        Prefix {
            letters: Cow::Borrowed("zu"),
            counts: flexion::valid!(PrefixCounts::new(128, 0, 142)),
        },
        Prefix {
            letters: Cow::Borrowed("zugute"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("zurecht"),
            counts: flexion::valid!(PrefixCounts::new(7, 0, 7)),
        },
        Prefix {
            letters: Cow::Borrowed("zurück"),
            counts: flexion::valid!(PrefixCounts::new(59, 0, 59)),
        },
        Prefix {
            letters: Cow::Borrowed("zusammen"),
            counts: flexion::valid!(PrefixCounts::new(77, 0, 78)),
        },
        Prefix {
            letters: Cow::Borrowed("zuvor"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("zwischen"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("ähnlich"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("üb"),
            counts: flexion::valid!(PrefixCounts::new(0, 0, 0)),
        },
        Prefix {
            letters: Cow::Borrowed("übel"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
        Prefix {
            letters: Cow::Borrowed("über"),
            counts: flexion::valid!(PrefixCounts::new(19, 113, 138)),
        },
        Prefix {
            letters: Cow::Borrowed("überein"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("übereinander"),
            counts: flexion::valid!(PrefixCounts::new(3, 0, 3)),
        },
        Prefix {
            letters: Cow::Borrowed("übrig"),
            counts: flexion::valid!(PrefixCounts::new(2, 0, 2)),
        },
    ]),
    listed: Cow::Borrowed(&[
        (Cow::Borrowed("abalienieren"), Separation::Inseparable),
        (Cow::Borrowed("abandonnieren"), Separation::Inseparable),
        (Cow::Borrowed("abbreviieren"), Separation::Inseparable),
        (Cow::Borrowed("abdizieren"), Separation::Inseparable),
        (Cow::Borrowed("aberrieren"), Separation::Inseparable),
        (Cow::Borrowed("abfretten"), Separation::Neither),
        (Cow::Borrowed("abhandenkommen"), Separation::Neither),
        (Cow::Borrowed("abhorreszieren"), Separation::Inseparable),
        (Cow::Borrowed("abhorrieren"), Separation::Inseparable),
        (Cow::Borrowed("abiturieren"), Separation::Inseparable),
        (Cow::Borrowed("abonnieren"), Separation::Inseparable),
        (Cow::Borrowed("absentieren"), Separation::Inseparable),
        (Cow::Borrowed("abservieren"), Separation::Inseparable),
        (Cow::Borrowed("absolvieren"), Separation::Inseparable),
        (Cow::Borrowed("abstrahieren"), Separation::Inseparable),
        (Cow::Borrowed("abstrudeln"), Separation::Neither),
        (Cow::Borrowed("abzwacken"), Separation::Neither),
        (Cow::Borrowed("achteln"), Separation::Neither),
        (Cow::Borrowed("alleinlassen"), Separation::Neither),
        (Cow::Borrowed("allemachen"), Separation::Neither),
        (Cow::Borrowed("altern"), Separation::Neither),
        (Cow::Borrowed("altertümeln"), Separation::Neither),
        (Cow::Borrowed("altmachen"), Separation::Neither),
        (Cow::Borrowed("analysieren"), Separation::Inseparable),
        (Cow::Borrowed("anfauchen"), Separation::Neither),
        (Cow::Borrowed("angeln"), Separation::Neither),
        (Cow::Borrowed("anglisieren"), Separation::Inseparable),
        (Cow::Borrowed("animieren"), Separation::Inseparable),
        (Cow::Borrowed("ankern"), Separation::Neither),
        (Cow::Borrowed("annektieren"), Separation::Inseparable),
        (Cow::Borrowed("annihilieren"), Separation::Inseparable),
        (Cow::Borrowed("annoncieren"), Separation::Inseparable),
        (Cow::Borrowed("annullieren"), Separation::Inseparable),
        (Cow::Borrowed("anodisieren"), Separation::Inseparable),
        (Cow::Borrowed("anonymisieren"), Separation::Inseparable),
        (
            Cow::Borrowed("anthropomorphisieren"),
            Separation::Inseparable,
        ),
        (Cow::Borrowed("antichambrieren"), Separation::Inseparable),
        (Cow::Borrowed("antikisieren"), Separation::Inseparable),
        (Cow::Borrowed("antworten"), Separation::Neither),
        (Cow::Borrowed("anästhesieren"), Separation::Inseparable),
        (Cow::Borrowed("aufkonzentrieren"), Separation::Inseparable),
        (Cow::Borrowed("aufrechterhalten"), Separation::Neither),
        (Cow::Borrowed("ausbeuteln"), Separation::Neither),
        (Cow::Borrowed("auserwählen"), Separation::Inseparable),
        (Cow::Borrowed("beamen"), Separation::Neither),
        (Cow::Borrowed("beamtshandeln"), Separation::Neither),
        (Cow::Borrowed("beantragen"), Separation::Neither),
        (Cow::Borrowed("beatboxen"), Separation::Neither),
        (Cow::Borrowed("beauftragen"), Separation::Neither),
        (Cow::Borrowed("beben"), Separation::Neither),
        (Cow::Borrowed("bechern"), Separation::Neither),
        (Cow::Borrowed("bedingen"), Separation::Neither),
        (Cow::Borrowed("bedünken"), Separation::Neither),
        (Cow::Borrowed("befehlen"), Separation::Neither),
        (Cow::Borrowed("begeben"), Separation::Neither),
        (Cow::Borrowed("begegnen"), Separation::Neither),
        (Cow::Borrowed("begehren"), Separation::Neither),
        (Cow::Borrowed("begeistern"), Separation::Neither),
        (Cow::Borrowed("begleiten"), Separation::Neither),
        (Cow::Borrowed("behängen"), Separation::Neither),
        (Cow::Borrowed("beichten"), Separation::Neither),
        (Cow::Borrowed("beieinanderhalten"), Separation::Neither),
        (Cow::Borrowed("beigen"), Separation::Neither),
        (Cow::Borrowed("beinhalten"), Separation::Inseparable),
        (Cow::Borrowed("beissen"), Separation::Neither),
        (Cow::Borrowed("beizen"), Separation::Neither),
        (Cow::Borrowed("beißen"), Separation::Neither),
        (Cow::Borrowed("beleiben"), Separation::Neither),
        (Cow::Borrowed("belfern"), Separation::Neither),
        (Cow::Borrowed("bellen"), Separation::Neither),
        (Cow::Borrowed("bemitleiden"), Separation::Neither),
        (Cow::Borrowed("benedeien"), Separation::Neither),
        (Cow::Borrowed("bereiten"), Separation::Neither),
        (Cow::Borrowed("bergen"), Separation::Neither),
        (Cow::Borrowed("bersten"), Separation::Neither),
        (Cow::Borrowed("beschaffen"), Separation::Neither),
        (Cow::Borrowed("bescheren"), Separation::Neither),
        (Cow::Borrowed("bessern"), Separation::Neither),
        (Cow::Borrowed("besserstellen"), Separation::Neither),
        (Cow::Borrowed("bestehenbleiben"), Separation::Neither),
        (Cow::Borrowed("beten"), Separation::Neither),
        (Cow::Borrowed("betteln"), Separation::Neither),
        (Cow::Borrowed("betten"), Separation::Neither),
        (Cow::Borrowed("beugen"), Separation::Neither),
        (Cow::Borrowed("beulen"), Separation::Neither),
        (Cow::Borrowed("beuteln"), Separation::Neither),
        (Cow::Borrowed("beuten"), Separation::Neither),
        (Cow::Borrowed("bevorstehen"), Separation::Neither),
        (Cow::Borrowed("beychten"), Separation::Neither),
        (Cow::Borrowed("beyssen"), Separation::Neither),
        (Cow::Borrowed("beyßen"), Separation::Neither),
        (Cow::Borrowed("dableiben"), Separation::Separable),
        (Cow::Borrowed("dahaben"), Separation::Separable),
        (Cow::Borrowed("dahinterkommen"), Separation::Neither),
        (Cow::Borrowed("dalassen"), Separation::Separable),
        (Cow::Borrowed("daliegen"), Separation::Separable),
        (Cow::Borrowed("danisieren"), Separation::Inseparable),
        (Cow::Borrowed("daraufhalten"), Separation::Neither),
        (Cow::Borrowed("darben"), Separation::Neither),
        (Cow::Borrowed("darreichen"), Separation::Neither),
        (Cow::Borrowed("darunterhalten"), Separation::Neither),
        (Cow::Borrowed("dasitzen"), Separation::Separable),
        (Cow::Borrowed("dastehen"), Separation::Separable),
        (Cow::Borrowed("datieren"), Separation::Inseparable),
        (Cow::Borrowed("dealen"), Separation::Neither),
        (Cow::Borrowed("deckeln"), Separation::Neither),
        (Cow::Borrowed("decken"), Separation::Neither),
        (Cow::Borrowed("degenerieren"), Separation::Neither),
        (Cow::Borrowed("dehnen"), Separation::Neither),
        (Cow::Borrowed("deichseln"), Separation::Neither),
        (Cow::Borrowed("demütigen"), Separation::Neither),
        (Cow::Borrowed("dengeln"), Separation::Neither),
        (Cow::Borrowed("denken"), Separation::Neither),
        (Cow::Borrowed("deuteln"), Separation::Neither),
        (Cow::Borrowed("deuten"), Separation::Neither),
        (Cow::Borrowed("deutschtümeln"), Separation::Neither),
        (Cow::Borrowed("drangsalieren"), Separation::Inseparable),
        (Cow::Borrowed("durchdenken"), Separation::Inseparable),
        (Cow::Borrowed("durchfahren"), Separation::Inseparable),
        (Cow::Borrowed("durchleuchten"), Separation::Inseparable),
        (Cow::Borrowed("durchlüften"), Separation::Inseparable),
        (Cow::Borrowed("durchnässen"), Separation::Inseparable),
        (Cow::Borrowed("durchqueren"), Separation::Inseparable),
        (Cow::Borrowed("durchreisen"), Separation::Inseparable),
        (Cow::Borrowed("durchschreiten"), Separation::Inseparable),
        (Cow::Borrowed("durchstöbern"), Separation::Inseparable),
        (Cow::Borrowed("durchwachen"), Separation::Inseparable),
        (Cow::Borrowed("durchwandern"), Separation::Inseparable),
        (Cow::Borrowed("durchzechen"), Separation::Inseparable),
        (Cow::Borrowed("durchzucken"), Separation::Inseparable),
        (Cow::Borrowed("einigen"), Separation::Neither),
        (Cow::Borrowed("einleuchten"), Separation::Neither),
        (Cow::Borrowed("eintrocknen"), Separation::Neither),
        (Cow::Borrowed("entern"), Separation::Neither),
        (Cow::Borrowed("entflechten"), Separation::Neither),
        (Cow::Borrowed("entgegnen"), Separation::Neither),
        (Cow::Borrowed("entgelten"), Separation::Neither),
        (Cow::Borrowed("entlangfahren"), Separation::Neither),
        (Cow::Borrowed("entsenden"), Separation::Neither),
        (Cow::Borrowed("erben"), Separation::Neither),
        (Cow::Borrowed("erden"), Separation::Neither),
        (Cow::Borrowed("ergeben"), Separation::Neither),
        (Cow::Borrowed("ergetzen"), Separation::Neither),
        (Cow::Borrowed("erhängen"), Separation::Neither),
        (Cow::Borrowed("ernten"), Separation::Neither),
        (Cow::Borrowed("erschrecken"), Separation::Neither),
        (Cow::Borrowed("erweichen"), Separation::Neither),
        (Cow::Borrowed("erzen"), Separation::Neither),
        (Cow::Borrowed("feilschen"), Separation::Neither),
        (Cow::Borrowed("festigen"), Separation::Neither),
        (Cow::Borrowed("fremdficken"), Separation::Separable),
        (Cow::Borrowed("fremdgehen"), Separation::Separable),
        (Cow::Borrowed("geben"), Separation::Neither),
        (Cow::Borrowed("gebrauchen"), Separation::Neither),
        (Cow::Borrowed("gecken"), Separation::Neither),
        (Cow::Borrowed("gegenbeschuldigen"), Separation::Inseparable),
        (Cow::Borrowed("gegnen"), Separation::Neither),
        (Cow::Borrowed("gehaben"), Separation::Neither),
        (Cow::Borrowed("gehen"), Separation::Neither),
        (Cow::Borrowed("gehren"), Separation::Neither),
        (Cow::Borrowed("geigen"), Separation::Neither),
        (Cow::Borrowed("geisseln"), Separation::Neither),
        (Cow::Borrowed("geizen"), Separation::Neither),
        (Cow::Borrowed("geißeln"), Separation::Neither),
        (Cow::Borrowed("gellen"), Separation::Neither),
        (Cow::Borrowed("gelten"), Separation::Neither),
        (Cow::Borrowed("gendern"), Separation::Neither),
        (Cow::Borrowed("genugtun"), Separation::Neither),
        (Cow::Borrowed("gerben"), Separation::Neither),
        (Cow::Borrowed("gernhaben"), Separation::Neither),
        (Cow::Borrowed("geten"), Separation::Neither),
        (Cow::Borrowed("gutachten"), Separation::Neither),
        (Cow::Borrowed("heimlichtun"), Separation::Neither),
        (Cow::Borrowed("heimsen"), Separation::Neither),
        (Cow::Borrowed("herbsteln"), Separation::Neither),
        (Cow::Borrowed("herbsten"), Separation::Neither),
        (Cow::Borrowed("hercheln"), Separation::Neither),
        (Cow::Borrowed("herrklären"), Separation::Inseparable),
        (Cow::Borrowed("herrschen"), Separation::Neither),
        (Cow::Borrowed("herumkrebsen"), Separation::Neither),
        (Cow::Borrowed("herzen"), Separation::Neither),
        (Cow::Borrowed("herüberkommen"), Separation::Neither),
        (Cow::Borrowed("hindern"), Separation::Neither),
        (Cow::Borrowed("hindurchgehen"), Separation::Neither),
        (Cow::Borrowed("hinken"), Separation::Neither),
        (Cow::Borrowed("hintragen"), Separation::Neither),
        (Cow::Borrowed("hinüberkönnen"), Separation::Neither),
        (Cow::Borrowed("inlinern"), Separation::Neither),
        (Cow::Borrowed("irregularisieren"), Separation::Inseparable),
        (Cow::Borrowed("kobern"), Separation::Neither),
        (Cow::Borrowed("kochen"), Separation::Neither),
        (Cow::Borrowed("kokeln"), Separation::Neither),
        (Cow::Borrowed("koksen"), Separation::Neither),
        (Cow::Borrowed("kollern"), Separation::Neither),
        (Cow::Borrowed("kommen"), Separation::Neither),
        (Cow::Borrowed("kontakten"), Separation::Neither),
        (Cow::Borrowed("konterfeien"), Separation::Neither),
        (Cow::Borrowed("kontern"), Separation::Neither),
        (Cow::Borrowed("koppeln"), Separation::Neither),
        (Cow::Borrowed("koppen"), Separation::Neither),
        (Cow::Borrowed("kosen"), Separation::Neither),
        (Cow::Borrowed("kosten"), Separation::Neither),
        (Cow::Borrowed("koten"), Separation::Neither),
        (Cow::Borrowed("kotzen"), Separation::Neither),
        (Cow::Borrowed("kundschaften"), Separation::Neither),
        (Cow::Borrowed("langweilen"), Separation::Neither),
        (Cow::Borrowed("masshalten"), Separation::Separable),
        (Cow::Borrowed("massnehmen"), Separation::Separable),
        (Cow::Borrowed("massschneidern"), Separation::Neither),
        (Cow::Borrowed("maßschneidern"), Separation::Neither),
        (Cow::Borrowed("missbrauchen"), Separation::Neither),
        (Cow::Borrowed("mitabstimmen"), Separation::Neither),
        (Cow::Borrowed("mittagessen"), Separation::Inseparable),
        (Cow::Borrowed("mißbrauchen"), Separation::Neither),
        (Cow::Borrowed("nachtwandeln"), Separation::Inseparable),
        (Cow::Borrowed("obwalten"), Separation::Neither),
        (Cow::Borrowed("offenbaren"), Separation::Inseparable),
        (Cow::Borrowed("randalieren"), Separation::Inseparable),
        (Cow::Borrowed("randomisieren"), Separation::Inseparable),
        (Cow::Borrowed("rangeln"), Separation::Neither),
        (Cow::Borrowed("rangieren"), Separation::Inseparable),
        (Cow::Borrowed("ranken"), Separation::Neither),
        (Cow::Borrowed("ranzen"), Separation::Neither),
        (Cow::Borrowed("rauschen"), Separation::Neither),
        (Cow::Borrowed("rebeln"), Separation::Neither),
        (Cow::Borrowed("rechen"), Separation::Neither),
        (Cow::Borrowed("rechnen"), Separation::Neither),
        (Cow::Borrowed("rechtdrehen"), Separation::Neither),
        (Cow::Borrowed("rechten"), Separation::Neither),
        (Cow::Borrowed("rechtfertigen"), Separation::Neither),
        (Cow::Borrowed("recken"), Separation::Neither),
        (Cow::Borrowed("reden"), Separation::Neither),
        (Cow::Borrowed("reffen"), Separation::Neither),
        (Cow::Borrowed("regeln"), Separation::Neither),
        (Cow::Borrowed("regen"), Separation::Neither),
        (Cow::Borrowed("regenerieren"), Separation::Neither),
        (Cow::Borrowed("regnen"), Separation::Neither),
        (Cow::Borrowed("reiben"), Separation::Neither),
        (Cow::Borrowed("reichen"), Separation::Neither),
        (Cow::Borrowed("reifen"), Separation::Neither),
        (Cow::Borrowed("reihen"), Separation::Neither),
        (Cow::Borrowed("reihern"), Separation::Neither),
        (Cow::Borrowed("reimen"), Separation::Neither),
        (Cow::Borrowed("reinfizieren"), Separation::Inseparable),
        (Cow::Borrowed("reinigen"), Separation::Neither),
        (
            Cow::Borrowed("reinstitutionalisieren"),
            Separation::Inseparable,
        ),
        (Cow::Borrowed("reissen"), Separation::Neither),
        (Cow::Borrowed("reiten"), Separation::Neither),
        (Cow::Borrowed("reizen"), Separation::Neither),
        (Cow::Borrowed("reißen"), Separation::Neither),
        (Cow::Borrowed("rekeln"), Separation::Neither),
        (Cow::Borrowed("rempeln"), Separation::Neither),
        (Cow::Borrowed("rendern"), Separation::Neither),
        (Cow::Borrowed("renken"), Separation::Neither),
        (Cow::Borrowed("rennen"), Separation::Neither),
        (Cow::Borrowed("reuen"), Separation::Neither),
        (Cow::Borrowed("reuten"), Separation::Neither),
        (Cow::Borrowed("reviewen"), Separation::Neither),
        (Cow::Borrowed("rumoren"), Separation::Inseparable),
        (Cow::Borrowed("rumpeln"), Separation::Neither),
        (Cow::Borrowed("rumsen"), Separation::Neither),
        (Cow::Borrowed("rückwärtsfahren"), Separation::Neither),
        (Cow::Borrowed("satteln"), Separation::Neither),
        (Cow::Borrowed("schiefern"), Separation::Neither),
        (Cow::Borrowed("schönfinkeln"), Separation::Neither),
        (Cow::Borrowed("umarmen"), Separation::Inseparable),
        (Cow::Borrowed("umeinanderstehen"), Separation::Neither),
        (Cow::Borrowed("umfahren"), Separation::Inseparable),
        (Cow::Borrowed("umfangen"), Separation::Inseparable),
        (Cow::Borrowed("umfassen"), Separation::Inseparable),
        (Cow::Borrowed("umfliessen"), Separation::Inseparable),
        (Cow::Borrowed("umfließen"), Separation::Inseparable),
        (Cow::Borrowed("umfloren"), Separation::Inseparable),
        (Cow::Borrowed("umfrieden"), Separation::Inseparable),
        (Cow::Borrowed("umgarnen"), Separation::Inseparable),
        (Cow::Borrowed("umgeben"), Separation::Neither),
        (Cow::Borrowed("umgehen"), Separation::Inseparable),
        (Cow::Borrowed("umhinkönnen"), Separation::Neither),
        (Cow::Borrowed("umhäkeln"), Separation::Inseparable),
        (Cow::Borrowed("umhüllen"), Separation::Inseparable),
        (Cow::Borrowed("umklammern"), Separation::Inseparable),
        (Cow::Borrowed("umkreisen"), Separation::Inseparable),
        (Cow::Borrowed("umkämpfen"), Separation::Inseparable),
        (Cow::Borrowed("umlagern"), Separation::Inseparable),
        (Cow::Borrowed("umlohen"), Separation::Inseparable),
        (Cow::Borrowed("ummanteln"), Separation::Inseparable),
        (Cow::Borrowed("ummauern"), Separation::Inseparable),
        (Cow::Borrowed("umranden"), Separation::Inseparable),
        (Cow::Borrowed("umringen"), Separation::Neither),
        (Cow::Borrowed("umschiffen"), Separation::Inseparable),
        (Cow::Borrowed("umschliessen"), Separation::Inseparable),
        (Cow::Borrowed("umschließen"), Separation::Inseparable),
        (Cow::Borrowed("umschlingen"), Separation::Inseparable),
        (Cow::Borrowed("umschmeicheln"), Separation::Inseparable),
        (Cow::Borrowed("umschmelzen"), Separation::Neither),
        (Cow::Borrowed("umschweben"), Separation::Inseparable),
        (Cow::Borrowed("umspannen"), Separation::Inseparable),
        (Cow::Borrowed("umspülen"), Separation::Inseparable),
        (Cow::Borrowed("umstellen"), Separation::Inseparable),
        (Cow::Borrowed("umstreiten"), Separation::Inseparable),
        (Cow::Borrowed("umwalten"), Separation::Inseparable),
        (Cow::Borrowed("umwerben"), Separation::Inseparable),
        (Cow::Borrowed("umzingeln"), Separation::Inseparable),
        (Cow::Borrowed("umzäunen"), Separation::Inseparable),
        (Cow::Borrowed("unterbringen"), Separation::Separable),
        (Cow::Borrowed("unterbuttern"), Separation::Separable),
        (Cow::Borrowed("unterdöppen"), Separation::Separable),
        (Cow::Borrowed("unterfinanzieren"), Separation::Separable),
        (Cow::Borrowed("untergehen"), Separation::Separable),
        (Cow::Borrowed("unterheben"), Separation::Separable),
        (Cow::Borrowed("unterjubeln"), Separation::Separable),
        (Cow::Borrowed("unterkommen"), Separation::Separable),
        (Cow::Borrowed("untermischen"), Separation::Separable),
        (Cow::Borrowed("unterordnen"), Separation::Separable),
        (Cow::Borrowed("unterschieben"), Separation::Separable),
        (Cow::Borrowed("unterschlüpfen"), Separation::Separable),
        (Cow::Borrowed("untersetzen"), Separation::Separable),
        (Cow::Borrowed("untersinken"), Separation::Separable),
        (Cow::Borrowed("untertauchen"), Separation::Separable),
        (Cow::Borrowed("untervermieten"), Separation::Separable),
        (Cow::Borrowed("unterwinden"), Separation::Separable),
        (Cow::Borrowed("veranlassen"), Separation::Neither),
        (Cow::Borrowed("verbleichen"), Separation::Neither),
        (Cow::Borrowed("verbrauchen"), Separation::Neither),
        (Cow::Borrowed("verfechten"), Separation::Neither),
        (Cow::Borrowed("verflechten"), Separation::Neither),
        (Cow::Borrowed("vergeben"), Separation::Neither),
        (Cow::Borrowed("vergegenständlichen"), Separation::Neither),
        (Cow::Borrowed("vergegenwärtigen"), Separation::Neither),
        (Cow::Borrowed("vergeigen"), Separation::Neither),
        (Cow::Borrowed("vergeistigen"), Separation::Neither),
        (Cow::Borrowed("vergessen"), Separation::Neither),
        (Cow::Borrowed("vergeuden"), Separation::Neither),
        (Cow::Borrowed("vergewissern"), Separation::Neither),
        (Cow::Borrowed("verhängen"), Separation::Neither),
        (Cow::Borrowed("verleiden"), Separation::Neither),
        (Cow::Borrowed("verlorengehen"), Separation::Neither),
        (Cow::Borrowed("verschwimmen"), Separation::Neither),
        (Cow::Borrowed("versenden"), Separation::Neither),
        (Cow::Borrowed("verstoßen"), Separation::Neither),
        (Cow::Borrowed("vertragen"), Separation::Neither),
        (Cow::Borrowed("vollbringen"), Separation::Inseparable),
        (Cow::Borrowed("vollenden"), Separation::Inseparable),
        (Cow::Borrowed("vollführen"), Separation::Inseparable),
        (Cow::Borrowed("vollstrecken"), Separation::Inseparable),
        (Cow::Borrowed("vollziehen"), Separation::Inseparable),
        (Cow::Borrowed("vorankündigen"), Separation::Neither),
        (Cow::Borrowed("voreinstellen"), Separation::Inseparable),
        (Cow::Borrowed("vorfallen"), Separation::Neither),
        (Cow::Borrowed("vorherrschen"), Separation::Neither),
        (Cow::Borrowed("vorliebnehmen"), Separation::Neither),
        (Cow::Borrowed("vornüberbeugen"), Separation::Neither),
        (Cow::Borrowed("vorwegnehmen"), Separation::Neither),
        (Cow::Borrowed("vorübergehen"), Separation::Neither),
        (Cow::Borrowed("wachsen"), Separation::Neither),
        (Cow::Borrowed("wegelagern"), Separation::Neither),
        (Cow::Borrowed("widerhallen"), Separation::Separable),
        (Cow::Borrowed("widerspiegeln"), Separation::Separable),
        (Cow::Borrowed("wiederaufbauen"), Separation::Neither),
        (Cow::Borrowed("wiederauferstehen"), Separation::Neither),
        (Cow::Borrowed("wiederaufleben"), Separation::Neither),
        (Cow::Borrowed("wiederentfachen"), Separation::Inseparable),
        (Cow::Borrowed("wiedergutmachen"), Separation::Neither),
        (Cow::Borrowed("wiederherstellen"), Separation::Neither),
        (Cow::Borrowed("wiederholen"), Separation::Inseparable),
        (Cow::Borrowed("wundern"), Separation::Neither),
        (Cow::Borrowed("wundernehmen"), Separation::Neither),
        (Cow::Borrowed("zergen"), Separation::Neither),
        (Cow::Borrowed("zerren"), Separation::Neither),
        (Cow::Borrowed("zerspalten"), Separation::Neither),
        (Cow::Borrowed("zuckeln"), Separation::Neither),
        (Cow::Borrowed("zucken"), Separation::Neither),
        (Cow::Borrowed("zuckern"), Separation::Neither),
        (Cow::Borrowed("zufriedenstellen"), Separation::Neither),
        (Cow::Borrowed("zugrunderichten"), Separation::Neither),
        (Cow::Borrowed("zunichtemachen"), Separation::Neither),
        (Cow::Borrowed("zupasskommen"), Separation::Neither),
        (Cow::Borrowed("zupfen"), Separation::Neither),
        (Cow::Borrowed("zuppen"), Separation::Neither),
        (Cow::Borrowed("zurren"), Separation::Neither),
        (Cow::Borrowed("zusammensuchen"), Separation::Neither),
        (Cow::Borrowed("zuteilwerden"), Separation::Neither),
        (Cow::Borrowed("zutreffen"), Separation::Neither),
        (Cow::Borrowed("zuwiderhandeln"), Separation::Neither),
        (Cow::Borrowed("zuzeln"), Separation::Neither),
        (Cow::Borrowed("überanstrengen"), Separation::Neither),
        (Cow::Borrowed("überbacken"), Separation::Separable),
        (Cow::Borrowed("überbeugen"), Separation::Separable),
        (Cow::Borrowed("überbleiben"), Separation::Separable),
        (Cow::Borrowed("überdecken"), Separation::Separable),
        (Cow::Borrowed("überessen"), Separation::Neither),
        (Cow::Borrowed("übergeben"), Separation::Neither),
        (Cow::Borrowed("übergießen"), Separation::Separable),
        (Cow::Borrowed("übergreifen"), Separation::Separable),
        (Cow::Borrowed("überhandnehmen"), Separation::Neither),
        (Cow::Borrowed("überhelfen"), Separation::Separable),
        (Cow::Borrowed("überlaufen"), Separation::Separable),
        (Cow::Borrowed("überleiten"), Separation::Separable),
        (Cow::Borrowed("überordnen"), Separation::Separable),
        (Cow::Borrowed("überrinnen"), Separation::Separable),
        (Cow::Borrowed("überschießen"), Separation::Separable),
        (Cow::Borrowed("überschreiben"), Separation::Neither),
        (Cow::Borrowed("überschäumen"), Separation::Separable),
        (Cow::Borrowed("übersiedeln"), Separation::Separable),
        (Cow::Borrowed("überspielen"), Separation::Separable),
        (Cow::Borrowed("übertreten"), Separation::Separable),
        (Cow::Borrowed("übertünchen"), Separation::Neither),
        (Cow::Borrowed("überwechseln"), Separation::Separable),
        (Cow::Borrowed("überwerfen"), Separation::Separable),
        (Cow::Borrowed("überziehen"), Separation::Separable),
    ]),
    placement: Cow::Borrowed(&[
        After,  // PRES_1_SG
        After,  // PRES_1_PL
        After,  // PRES_2_SG
        After,  // PRES_2_PL
        After,  // PRES_3_SG
        After,  // PRES_3_PL
        After,  // PRET_1_SG
        After,  // PRET_1_PL
        After,  // PRET_2_SG
        After,  // PRET_2_PL
        After,  // PRET_3_SG
        After,  // PRET_3_PL
        After,  // SUBJ1_1_SG
        After,  // SUBJ1_1_PL
        After,  // SUBJ1_2_SG
        After,  // SUBJ1_2_PL
        After,  // SUBJ1_3_SG
        After,  // SUBJ1_3_PL
        After,  // SUBJ2_1_SG
        After,  // SUBJ2_1_PL
        After,  // SUBJ2_2_SG
        After,  // SUBJ2_2_PL
        After,  // SUBJ2_3_SG
        After,  // SUBJ2_3_PL
        Before, // SUBORDINATE_PRES_1_SG
        Before, // SUBORDINATE_PRES_1_PL
        Before, // SUBORDINATE_PRES_2_SG
        Before, // SUBORDINATE_PRES_2_PL
        Before, // SUBORDINATE_PRES_3_SG
        Before, // SUBORDINATE_PRES_3_PL
        Before, // SUBORDINATE_PRET_1_SG
        Before, // SUBORDINATE_PRET_1_PL
        Before, // SUBORDINATE_PRET_2_SG
        Before, // SUBORDINATE_PRET_2_PL
        Before, // SUBORDINATE_PRET_3_SG
        Before, // SUBORDINATE_PRET_3_PL
        Before, // SUBORDINATE_SUBJ1_1_SG
        Before, // SUBORDINATE_SUBJ1_1_PL
        Before, // SUBORDINATE_SUBJ1_2_SG
        Before, // SUBORDINATE_SUBJ1_2_PL
        Before, // SUBORDINATE_SUBJ1_3_SG
        Before, // SUBORDINATE_SUBJ1_3_PL
        Before, // SUBORDINATE_SUBJ2_1_SG
        Before, // SUBORDINATE_SUBJ2_1_PL
        Before, // SUBORDINATE_SUBJ2_2_SG
        Before, // SUBORDINATE_SUBJ2_2_PL
        Before, // SUBORDINATE_SUBJ2_3_SG
        Before, // SUBORDINATE_SUBJ2_3_PL
        After,  // IMPERATIVE_SG
        After,  // IMPERATIVE_PL
        Before, // INFINITIVE
        Before, // ZU_INFINITIVE
        Before, // PARTICIPLE_PRES
        Before, // PARTICIPLE_PAST
    ]),
    drops: Cow::Borrowed(&[
        Cow::Borrowed(""),   // PRES_1_SG
        Cow::Borrowed(""),   // PRES_1_PL
        Cow::Borrowed(""),   // PRES_2_SG
        Cow::Borrowed(""),   // PRES_2_PL
        Cow::Borrowed(""),   // PRES_3_SG
        Cow::Borrowed(""),   // PRES_3_PL
        Cow::Borrowed(""),   // PRET_1_SG
        Cow::Borrowed(""),   // PRET_1_PL
        Cow::Borrowed(""),   // PRET_2_SG
        Cow::Borrowed(""),   // PRET_2_PL
        Cow::Borrowed(""),   // PRET_3_SG
        Cow::Borrowed(""),   // PRET_3_PL
        Cow::Borrowed(""),   // SUBJ1_1_SG
        Cow::Borrowed(""),   // SUBJ1_1_PL
        Cow::Borrowed(""),   // SUBJ1_2_SG
        Cow::Borrowed(""),   // SUBJ1_2_PL
        Cow::Borrowed(""),   // SUBJ1_3_SG
        Cow::Borrowed(""),   // SUBJ1_3_PL
        Cow::Borrowed(""),   // SUBJ2_1_SG
        Cow::Borrowed(""),   // SUBJ2_1_PL
        Cow::Borrowed(""),   // SUBJ2_2_SG
        Cow::Borrowed(""),   // SUBJ2_2_PL
        Cow::Borrowed(""),   // SUBJ2_3_SG
        Cow::Borrowed(""),   // SUBJ2_3_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRES_1_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRES_1_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRES_2_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRES_2_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRES_3_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRES_3_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRET_1_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRET_1_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRET_2_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRET_2_PL
        Cow::Borrowed(""),   // SUBORDINATE_PRET_3_SG
        Cow::Borrowed(""),   // SUBORDINATE_PRET_3_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_1_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_1_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_2_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_2_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_3_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ1_3_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_1_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_1_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_2_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_2_PL
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_3_SG
        Cow::Borrowed(""),   // SUBORDINATE_SUBJ2_3_PL
        Cow::Borrowed(""),   // IMPERATIVE_SG
        Cow::Borrowed(""),   // IMPERATIVE_PL
        Cow::Borrowed(""),   // INFINITIVE
        Cow::Borrowed(""),   // ZU_INFINITIVE
        Cow::Borrowed(""),   // PARTICIPLE_PRES
        Cow::Borrowed("ge"), // PARTICIPLE_PAST
    ]),
    // How an inseparable prefix meets the rest's form, by the form's first
    // letter: what the two become.
    junctions: Cow::Borrowed(&[]),
};
