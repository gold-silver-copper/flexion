//! Words whose spelling their key doesn't show, as the dictionary writes
//! them: a caller who types a word without its marks means this. Marks a
//! declension writes itself aren't listed.

use std::borrow::Cow;

/// 17 words.
pub(super) static SPELLINGS: &[(Cow<'static, str>, Cow<'static, str>)] = flexion::spellings! {
    "ducentesimus" => "ducentēsimus",
    "ducenti" => "ducentī",
    "ducenus" => "ducēnus",
    "duo" => "duo",
    "duodecentesimus" => "duodēcentēsimus",
    "duodenonagesimus" => "duodēnōnāgēsimus",
    "duodeoctogesimus" => "duodēoctōgēsimus",
    "duoetvicesimus" => "duoetvīcēsimus",
    "iidus" => "iidus",
    "nonuplus" => "nōnuplus",
    "novenus" => "novēnus",
    "octogenus" => "octōgēnus",
    "octogesimus" => "octōgēsimus",
    "octonus" => "octōnus",
    "undecentesimus" => "ūndēcentēsimus",
    "unetvicesimus" => "ūnetvīcēsimus",
    "vigecuplus" => "vīgecuplus",
};
