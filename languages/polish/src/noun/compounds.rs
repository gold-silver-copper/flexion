//! How a word written in parts inflects: only its last part (`Last`), each
//! part as the word it is (`Each`), or only its first, the rest kept
//! (`First`). The first part decides, with what joins it (`-` or a
//! space, last), by its ending (the longest rule it has), or as listed.

use flexion::Choice;
use flexion::Compound::{self, *};

/// 4 rules and 14 listed first parts.
pub(super) const COMPOUND: Choice<'static, Compound> = flexion::choice! {
    rules {
        " " => [Last 1],
        "-" => [Last 60, Each 18],
        "a-" => [Each 7, Last 3],
        "s-" => [Last 7],
    }
    listed {
        Last => [
            "beta-", "coca-", "hula-",
        ],
        Each => [
            "chłopek-", "czary-", "kogel-", "koszałki-", "kupno-", "miasto-", "misie-", "polak-",
            "powieść-", "temat-", "trele-",
        ],
    }
};
