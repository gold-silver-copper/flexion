//! How a word written in parts inflects: only its last part (`Last`), each
//! part as the word it is (`Each`), or only its first, the rest kept
//! (`First`). The first part decides, with what joins it (`-` or a
//! space, last), by its ending (the longest rule it has), or as listed.

use flexion::Choice;
use flexion::Compound::{self, *};

/// 3 rules and 1 listed first part.
pub(super) const COMPOUND: Choice<'static, Compound> = flexion::choice! {
    rules {
        " " => [Last 1],
        "-" => [Last 978, Each 1],
        "о-" => [Last 853],
    }
    listed {
        Each => [
            "какой-",
        ],
    }
};
