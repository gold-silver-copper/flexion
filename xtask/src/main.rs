//! `cargo xtask <command> <language>`:
//!
//! - `extract`: read the language's Kaikki dumps into a lexeme cache
//!   (`--to <file>`: elsewhere), printing counts (`--examples`: and words,
//!   for a language with a sealed list only with `--custodian`);
//! - `build`: learn the language's grammar, measure it, and write its crate,
//!   only the files whose bytes changed, its report's facts beside its
//!   README, then the root README's tables from every crate's facts (see
//!   `summary`). What it learned and the run's bundle of every scored form
//!   (see `flexion_train::bundle`) are
//!   saved in `target/build-cache/`, under a key of everything it was
//!   computed from but the printer (see `flexion_train::saved`): a build
//!   whose key is saved only reprints (`--relearn`: learn afresh all the
//!   same). `--ship-only` writes only `src/`, with uncalibrated defaults;
//!   it skips measurement, leaves the measured cache alone and ignores
//!   `--relearn`. `build all` or `build a,b`: those languages, each in a
//!   process of its own, its output in `target/build-cache/logs/`
//!   (`--lanes N`: N at once, longest first, never two that need much
//!   memory, Finnish and Turkish; `--wrap "<command>"`: each run behind
//!   that command, split at spaces, as `systemd-run --user --scope -q -p
//!   MemoryMax=16G -p MemorySwapMax=0`);
//! - `readme`: rewrite a built crate's README, its report from the facts
//!   the crate keeps (both it
//!   and `build` write into the workspace the current directory is in, and
//!   refuse to run where that is not the checkout this binary was built
//!   from: `--workspace <dir>` names the one to write into);
//! - `try`: learn on eight tenths of the words, fit the sharpness on a
//!   ninth (see `flexion_train::Split`) and score the held-out tenth, the
//!   development tenth (`--final`: the tenth the READMEs report, on
//!   `build`'s split; it isn't what changes are judged on) (`--quick`: without fitting the
//!   sharpness, from the headword and the principal parts only; `--fold N`:
//!   score tenth N;
//!   `--given`: also with 1, 2, 3 deterministically sampled forms given when quick;
//!   `--save <file>`: every scored form's outcome, a bundle (see
//!   `flexion_train::bundle`), for `compare`;
//!   `--hold-cells auto|<cells>`: hold those cells out of training and
//!   score them; `--train-share 25|50|100`: train on that share of the
//!   words; `--drop-cells 50`: take that share of each training table's
//!   cells out; `--pool`: small parts of speech on four tenths;
//!   `--diagnose`: how well the paradigms build words apart from how well
//!   one is chosen, and how much vowel length the letters tell;
//!   `--without-editions`: learn from the main dump's words only);
//! - `compare <a> <b>`: two saved `try` runs, paired word by word, in all
//!   and by word group (`--apart <text>`: the cells whose name has it
//!   apart from the rest) (or two sweeps: every language's, with their time
//!   and memory); `--strict` requires identical input rosters and scored cells;
//! - `sweep <dir>`: `try --quick` for every language, each in a process of
//!   its own, its outcomes saved in `<dir>` with its output (`<language>.log`),
//!   its time and peak memory in `<dir>/summary.tsv` (`--only a,b`: those
//!   languages; `--final`: the READMEs' tenth; `--pool`: small parts of
//!   speech on four tenths, as `try --pool`; `--lanes N` and `--wrap`: as
//!   `build`'s);
//! - `audit`: a sample of wrong answers with their kind (`--cells
//!   weak|<cells>`, `--n 200`);
//! - `nonce <file>`: English verbs against Albright & Hayes's nonce verbs;
//! - `inspect`: a word's readings and its table as `try` scores it, each cell
//!   marked right or wrong (`--word a,b`; `--parts`: also typed in full with the
//!   dictionary's principal parts given; `--holdout`: learned on the words
//!   `try` learns from), and a sample of irregular forms;
//! - `reverse`: forms read back to their word and cell (`--pos <part>`,
//!   `--fold 2|3`, `--n 100` surfaces a set), by a grammar learned from the
//!   tenth's training words alone (see `reverse` and `docs/reverse.md`);
//! - `seal`: the custodian's command: the language's word families over its
//!   whole extract, a share of them sealed (`--salt-file <file>`, `--share`
//!   0.05), their keys written to `<dir>/<language>.txt` (`--to <dir>`,
//!   default the sealed lists' directory), printing counts and the line that
//!   pins the list in `rewrite/sealed-families.pins` (see `sealed`);
//! - `sealed`: the sealed set's totals per part of speech, from the grammar
//!   `build` scores, never a word (`--out-dir <dir>`: where the totals'
//!   `<language>.tsv` goes, default `target/sealed`).
//!
//! Every command that loads an extract of a language with a pin loads it
//! without the sealed entries: its list, in `--sealed <dir>` or
//! `$FLEXION_SEALED` (default `~/.cache/flexion/sealed/families`), must have
//! the pinned hash and be made from the extract's dumps.
//!
//! And `cargo xtask sig23 <code>` (`deu`, `eng`, `fin`, `fra`, `grc`, `ita`,
//! `rus`, `san`, `spa`, `tur`): SIGMORPHON 2023 Part 1, learned from the
//! task's training file alone and scored as the official metric does, beside
//! our own suffix rules per cell, which are weaker than the task's baseline
//! (`--train <file>`, `--dev <file>`: default
//! `~/.cache/flexion/sigmorphon2023/<code>.trn`, `.dev`; `--out <file.tsv>`:
//! each row's answers; `--ranked`: compare a learned candidate selector;
//! `--queries` instead of `--dev`: predict unlabeled lemma/bundle pairs;
//! `--generic`: without the language's configuration;
//! see `sig23`); `sig23 all`: every task language, each in a process of its
//! own (`--lanes N`, default 8), and a manifest of the commit, the files and
//! the scores, in `--out-dir` (default `target/sig23`), refusing a checkout
//! with changes unless `--dirty`.
//!
//! And `cargo xtask gate`, with no language: format, clippy and the tests,
//! as CI runs them (`-p <pkg>`: that package's clippy and tests); `--cost
//! <all|a,b>`: each language crate's clean build (requires GNU `/usr/bin/time`),
//! failing if one peaks at `--max-rss-mb` (1536) or more (see `gate`).

mod audit;
mod bench;
mod editors;
mod gate;
mod lanes;
mod outcomes;
#[cfg(feature = "research")]
mod research;
mod reverse;
mod sealed;
mod sig23;
mod summary;
mod yardsticks;

use flexion_train::corpus::{Corpus, Teach, Views};
use flexion_train::extract::{self, Lexeme, PosData};
use flexion_train::spec::Language;
use flexion_train::{bundle, choose, eval, learn, measure, script};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Instant;

const USAGE: &str = "usage: cargo xtask <extract|build|readme|try|audit|bench|inspect|sealed> <language> [flags]; \
cargo xtask seal <language> --salt-file <file> [--share 0.05] [--to <dir>]; \
cargo xtask nonce <language> <file>; \
cargo xtask reverse <language> --pos <part> [--fold 2|3] [--n 100]; \
cargo xtask sweep <dir> [--only a,b | --one <lang>] [--lanes N] [--wrap <cmd>] [--final] [--diagnose] [--pool]; \
cargo xtask compare <a> <b> [--strict] [--apart <text>]; cargo research compare <a> <b> --why; \
cargo xtask sig23 <code> [--train <file>] [--dev <file> | --queries <file>] [--out <file.tsv>] [--wiktionary [--combine]] [--diagnose] [--generic] [--ranked]; \
cargo xtask sig23 all [--out-dir <dir>] [--lanes N] [--dirty]; \
cargo xtask gate [-p <pkg> | --cost <all|a,b>] [--max-rss-mb N]";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((command, rest)) = args.split_first()
        && command == "research"
    {
        #[cfg(feature = "research")]
        return research::run(rest);
        #[cfg(not(feature = "research"))]
        return Err(format!(
            "research is opt-in; use cargo research {}",
            rest.join(" ")
        ));
    }
    if args.first().is_some_and(|c| c == "gate") {
        return gate::run(args.get(1..).unwrap_or_default());
    }
    let Some(command) = args.first() else {
        return Err(USAGE.into());
    };
    let (name, parsed) = if args.get(1).is_some_and(|a| a == "--") {
        let Some(name) = args.get(2) else {
            return Err(USAGE.into());
        };
        let mut rest_only = Flags::default();
        rest_only
            .rest
            .extend(args.get(3..).unwrap_or_default().iter().cloned());
        (name, rest_only)
    } else {
        let Some(name) = args.get(1) else {
            return Err(USAGE.into());
        };
        if name.starts_with('-') {
            return Err(USAGE.into());
        }
        (name, Flags::parse(args.get(2..).unwrap_or_default())?)
    };
    parsed.validate_for(command)?;
    if let Some(dir) = parsed.values.get("--workspace") {
        let _ = WORKSPACE.set(given_workspace(dir)?);
    }
    if let Some(dir) = parsed.values.get("--sealed") {
        let _ = SEALED.set(dir.clone());
    }
    let flag = |f: &str| parsed.values.get(f).cloned();
    let switch = |f: &str| parsed.switches.contains(f);
    if command == "compare" {
        let b = parsed.rest.first().ok_or(USAGE)?;
        if switch("--why") {
            #[cfg(feature = "research")]
            return research::explain(name.as_ref(), b.as_ref(), flag("--apart").as_deref());
            #[cfg(not(feature = "research"))]
            return Err("use cargo research compare BEFORE.gz AFTER.gz --why".into());
        }
        return outcomes::compare(
            name.as_ref(),
            b.as_ref(),
            flag("--apart").as_deref(),
            switch("--strict"),
        );
    }
    let lanes = flag("--lanes")
        .map_or(Ok(1), |n| {
            n.parse::<std::num::NonZeroUsize>().map(usize::from)
        })
        .map_err(|_| "bad --lanes")?;
    let wrap = flag("--wrap");
    if command == "sweep" {
        let run = Sweep {
            dir: name.into(),
            last: switch("--final"),
            diagnose: switch("--diagnose"),
            pool: switch("--pool"),
        };
        if let Some(one) = flag("--one") {
            let lang = flexion_configs::by_name(&one).ok_or(format!("no language {one}"))?;
            return sweep_one(&run, &lang);
        }
        let langs = sweep_languages(flag("--only").as_deref())?;
        return sweep(&run, &langs, lanes, wrap.as_deref());
    }
    if command == "build" {
        // Refused before anything is learned, where it would write elsewhere.
        workspace()?;
        let relearn = switch("--relearn");
        let ship_only = switch("--ship-only");
        let langs: Vec<Language> = if name == "all" {
            flexion_configs::all()
        } else {
            name.split(',')
                .map(|n| flexion_configs::by_name(n).ok_or(format!("no language {n}")))
                .collect::<Result<_, _>>()?
        };
        match langs.as_slice() {
            [lang] if flag("--lanes").is_none() && wrap.is_none() => {
                build(lang, relearn, ship_only)?;
            }
            _ => build_all(&langs, relearn, ship_only, lanes, wrap.as_deref())?,
        }
        return if writes_root_readme(&parsed) {
            summary::write(&workspace()?)
        } else {
            Ok(())
        };
    }
    if command == "sig23" {
        let path = |f: &str| flag(f).map(PathBuf::from);
        sig23_flags(name, &parsed)?;
        if name == "all" {
            let lanes = flag("--lanes").map_or(8, |_| lanes);
            return sig23::all(path("--out-dir"), switch("--dirty"), lanes);
        }
        let options = sig23::Options {
            wiktionary: switch("--wiktionary"),
            combine: switch("--combine"),
            diagnose: switch("--diagnose"),
            generic: switch("--generic"),
            ranked: switch("--ranked"),
            queries: path("--queries"),
        };
        return sig23::run(name, path("--train"), path("--dev"), path("--out"), options);
    }
    let lang = flexion_configs::by_name(name).ok_or(format!("no language {name}"))?;
    let percent = |f: &str, default: u8| {
        flag(f).map_or(Ok(default), |v| {
            v.parse::<u8>()
                .ok()
                .filter(|&p| p <= 100)
                .ok_or(format!("bad {f}"))
        })
    };
    let last = switch("--final");
    let fold = flag("--fold").map_or(Ok(if last { eval::TEST } else { eval::DEVELOP }), |f| {
        f.parse::<u64>()
            .ok()
            .filter(|&f| f < 10)
            .ok_or("bad --fold (a tenth: 0 to 9)")
    })?;
    if command == "reverse" && !matches!(fold, 2 | 3) {
        return Err("reverse requires fold 2 or 3".into());
    }
    if fold == eval::TEST && !last {
        return Err("tenth 0 is the READMEs' test tenth: score it with --final".into());
    }
    match command.as_str() {
        "extract" => extract_command(&lang, &parsed, sealed::PINS),
        "readme" => readme(&lang).and_then(|()| summary::write(&workspace()?)),
        "try" => {
            let mut settings = choose::Settings::default();
            if let Some(g) = flag("--min-gain") {
                settings.min_gain = g.parse().map_err(|_| "bad --min-gain")?;
            }
            if let Some(b) = flag("--rule-bits") {
                settings.rule_bits = b.parse().map_err(|_| "bad --rule-bits")?;
            }
            if let Some(b) = flag("--letter-bits") {
                settings.letter_bits = b.parse().map_err(|_| "bad --letter-bits")?;
            }
            if let Some(s) = flag("--smoothing") {
                settings.smoothing = s.parse().map_err(|_| "bad --smoothing")?;
            }
            let options = TryOptions {
                settings,
                errors: flag("--errors")
                    .map_or(Ok(0), |e| e.parse::<usize>().map_err(|_| "bad --errors"))?,
                quick: switch("--quick"),
                test: fold,
                given: switch("--given"),
                save: flag("--save").map(PathBuf::from),
                hold: flag("--hold-cells"),
                share: percent("--train-share", 100)?,
                thin: percent("--drop-cells", 0)?,
                diagnose: switch("--diagnose"),
                pool: switch("--pool"),
                main_only: switch("--without-editions"),
            };
            try_language(&lang, flag("--pos").as_deref(), &options)
        }
        "audit" => {
            let data = load(&lang)?;
            let pos = flag("--pos").ok_or("audit needs --pos")?;
            let cells = flag("--cells");
            let options = audit::Options {
                pos: &pos,
                cells: cells.as_deref(),
                n: flag("--n").map_or(Ok(200), |n| n.parse().map_err(|_| "bad --n"))?,
                test: fold,
            };
            audit::run(&lang, &Corpus::new(&lang, &data)?, &options)
        }
        "nonce" => {
            let file = parsed.rest.first().ok_or(USAGE)?;
            let data = load(&lang)?;
            yardsticks::nonce(&lang, &Corpus::new(&lang, &data)?, file.as_ref())
        }
        "seal" => {
            let salt = flag("--salt-file").ok_or("seal needs --salt-file <file>")?;
            let share =
                flag("--share").map_or(Ok(0.05), |s| s.parse().map_err(|_| "bad --share"))?;
            let to = flag("--to").map_or_else(|| sealed::dir(None), PathBuf::from);
            let (header, data) = load_extract(&lang)?;
            let ask = sealed::Seal {
                salt_file: salt.as_ref(),
                share,
                to: &to,
            };
            sealed::seal(&lang, &header, &data, &ask)
        }
        "sealed" => {
            let list = sealed_list(&lang)?.ok_or_else(|| {
                format!(
                    "{} has no sealed list: no pin in rewrite/sealed-families.pins",
                    lang.name
                )
            })?;
            let (kept, held) = split_at(&lang, &cache(&lang), Some(&list))?;
            let out = flag("--out-dir").map_or_else(
                || workspace().map(|w| w.join("target").join("sealed")),
                |d| Ok(PathBuf::from(d)),
            )?;
            sealed::run(&lang, &Corpus::new(&lang, &kept)?, &held, &out)
        }
        "bench" => {
            let data = load(&lang)?;
            bench::run(
                &lang,
                &Corpus::new(&lang, &data)?,
                flag("--pos").as_deref(),
                flag("--dump").as_deref(),
            )
        }
        "reverse" => {
            let pos = flag("--pos").ok_or("reverse needs --pos")?;
            let n = flag("--n").map_or(Ok(100), |n| n.parse().map_err(|_| "bad --n"))?;
            let data = load(&lang)?;
            reverse::run(&lang, &Corpus::new(&lang, &data)?, &pos, fold, n)
        }
        "inspect" => inspect(
            &lang,
            flag("--pos").as_deref().unwrap_or("noun"),
            flag("--word").as_deref().map(|w| (w, switch("--parts"))),
            switch("--holdout").then_some(fold),
        ),
        _ => Err(USAGE.into()),
    }
}

/// Whether a `build` with these flags writes the root README's tables, once
/// every crate is written: the build that was asked for does, never one of
/// its workers.
fn writes_root_readme(flags: &Flags) -> bool {
    !flags.switches.contains("--worker")
}

/// `sig23 all` takes none of one language's flags, and one language none of
/// `all`'s.
fn sig23_flags(name: &str, parsed: &Flags) -> Result<(), String> {
    let given = |fs: &[&'static str]| {
        (fs.iter().copied())
            .find(|f| parsed.switches.contains(*f) || parsed.values.contains_key(*f))
    };
    let one = [
        "--train",
        "--dev",
        "--queries",
        "--out",
        "--wiktionary",
        "--combine",
        "--diagnose",
        "--generic",
        "--ranked",
        "--sealed",
    ];
    let every = ["--out-dir", "--dirty", "--lanes"];
    if parsed.values.contains_key("--sealed") && !parsed.switches.contains("--wiktionary") {
        return Err("sig23: --sealed is for --wiktionary, which loads an extract".into());
    }
    match (name == "all", given(&one), given(&every)) {
        (true, Some(f), _) => Err(format!("{f} is for one language, not `sig23 all`")),
        (false, _, Some(f)) => Err(format!("{f} is for `sig23 all`")),
        _ => Ok(()),
    }
}

/// The flags after a command and its first argument: those taking a value
/// (each once), the switches, and the rest (further arguments). A flag no
/// command knows, or one missing its value, is an error.
#[derive(Debug, Default, PartialEq)]
struct Flags {
    values: BTreeMap<String, String>,
    switches: BTreeSet<String>,
    rest: Vec<String>,
}

/// Single source of truth for every CLI flag: `(takes_value, allowed commands)`.
#[rustfmt::skip]
fn flag_spec(flag: &str) -> Option<(bool, &'static [&'static str])> {
    Some(match flag {
        // Valued flags.
        "--apart"       => (true,  &["compare"]),
        "--cells"       => (true,  &["audit"]),
        "--dev"         => (true,  &["sig23"]),
        "--queries"     => (true,  &["sig23"]),
        "--drop-cells"  => (true,  &["try"]),
        "--dump"        => (true,  &["bench"]),
        "--errors"      => (true,  &["try"]),
        "--fold"        => (true,  &["try", "audit", "inspect", "reverse"]),
        "--hold-cells"  => (true,  &["try"]),
        "--lanes"       => (true,  &["build", "sweep", "sig23"]),
        "--letter-bits" => (true,  &["try"]),
        "--min-gain"    => (true,  &["try"]),
        "--n"           => (true,  &["audit", "reverse"]),
        "--one"         => (true,  &["sweep"]),
        "--only"        => (true,  &["sweep"]),
        "--out"         => (true,  &["sig23"]),
        "--out-dir"     => (true,  &["sig23", "sealed"]),
        "--pos"         => (true,  &["try", "audit", "bench", "inspect", "reverse"]),
        "--rule-bits"   => (true,  &["try"]),
        "--salt-file"   => (true,  &["seal"]),
        "--save"        => (true,  &["try"]),
        "--sealed"      => (true,  &["build", "try", "sweep", "audit", "nonce", "bench", "inspect", "reverse", "sig23", "sealed"]),
        "--share"       => (true,  &["seal"]),
        "--smoothing"   => (true,  &["try"]),
        "--to"          => (true,  &["extract", "seal"]),
        "--train"       => (true,  &["sig23"]),
        "--train-share" => (true,  &["try"]),
        "--word"        => (true,  &["inspect"]),
        "--workspace"   => (true,  &["build", "readme"]),
        "--wrap"        => (true,  &["build", "sweep"]),
        // Switches.
        "--why"              => (false, &["compare"]),
        "--strict"           => (false, &["compare"]),
        "--combine"          => (false, &["sig23"]),
        "--custodian"        => (false, &["extract"]),
        "--diagnose"         => (false, &["sweep", "sig23", "try"]),
        "--dirty"            => (false, &["sig23"]),
        "--examples"         => (false, &["extract"]),
        "--generic"          => (false, &["sig23"]),
        "--ranked"           => (false, &["sig23"]),
        "--final"            => (false, &["sweep", "try", "audit", "inspect"]),
        "--given"            => (false, &["try"]),
        "--holdout"          => (false, &["inspect"]),
        "--parts"            => (false, &["inspect"]),
        "--pool"             => (false, &["sweep", "try"]),
        "--quick"            => (false, &["try"]),
        "--relearn"          => (false, &["build"]),
        "--ship-only"        => (false, &["build"]),
        "--wiktionary"       => (false, &["sig23"]),
        // Hidden: a `build` started by another for one language (see `build_jobs`).
        "--worker"           => (false, &["build"]),
        "--without-editions" => (false, &["try"]),
        _ => return None,
    })
}

impl Flags {
    fn parse(args: &[String]) -> Result<Flags, String> {
        let mut out = Flags::default();
        let mut args = args.iter();
        while let Some(a) = args.next() {
            if a == "--" {
                out.rest.extend(args.cloned());
                break;
            }
            if !a.starts_with('-') {
                out.rest.push(a.clone());
                continue;
            }
            let (flag, inline) = match a.split_once('=') {
                Some((f, v)) if flag_spec(f).is_some_and(|(valued, _)| valued) => (f, Some(v)),
                _ => (a.as_str(), None),
            };
            let Some((valued, _)) = flag_spec(flag) else {
                return Err(format!("unknown flag {a}; {USAGE}"));
            };
            if !valued {
                out.switches.insert(flag.to_string());
                continue;
            }
            let value = match inline {
                Some(v) if !v.is_empty() => v,
                Some(_) => return Err(format!("{flag} needs a value")),
                None => args
                    .next()
                    .map(String::as_str)
                    .filter(|&v| {
                        !v.is_empty()
                            && (v == "-" || !v.starts_with('-') || v.parse::<f64>().is_ok())
                    })
                    .ok_or_else(|| format!("{flag} needs a value"))?,
            };
            if out
                .values
                .insert(flag.to_string(), value.to_string())
                .is_some()
            {
                return Err(format!("{flag} given twice"));
            }
        }
        Ok(out)
    }

    fn validate_for(&self, command: &str) -> Result<(), String> {
        let extra_args = match command {
            "compare" | "nonce" => 1,
            "extract" | "build" | "readme" | "sweep" | "sig23" | "try" | "audit" | "bench"
            | "inspect" | "reverse" | "seal" | "sealed" => 0,
            _ => return Err(USAGE.into()),
        };
        for f in self.values.keys().chain(&self.switches) {
            if !flag_spec(f).is_some_and(|(_, cmds)| cmds.contains(&command)) {
                return Err(format!("{f} is not valid for `{command}`"));
            }
        }
        if self.rest.len() != extra_args {
            return match self.rest.get(extra_args) {
                Some(stray) => Err(format!("{command}: unexpected argument {stray}")),
                None => Err(format!("{command}: missing argument; {USAGE}")),
            };
        }
        if command == "inspect"
            && !self.switches.contains("--holdout")
            && (self.values.contains_key("--fold") || self.switches.contains("--final"))
        {
            return Err("inspect: --fold and --final require --holdout".into());
        }
        if self.switches.contains("--final")
            && self
                .values
                .get("--fold")
                .is_some_and(|f| f.parse::<u64>() != Ok(0))
        {
            return Err(format!(
                "{command}: --final scores tenth 0, not another --fold"
            ));
        }
        if command == "inspect"
            && self.switches.contains("--parts")
            && !self.values.contains_key("--word")
        {
            return Err("inspect: --parts requires --word".into());
        }
        if command == "sweep" && self.values.contains_key("--one") {
            for f in ["--only", "--lanes", "--wrap"] {
                if self.values.contains_key(f) {
                    return Err(format!("sweep: {f} cannot be combined with --one"));
                }
            }
        }
        Ok(())
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// The English Wiktionary's dump of a language: `~/.cache/flexion/dumps/<Name>.jsonl`.
fn dump(lang: &Language) -> PathBuf {
    home()
        .join(".cache/flexion/dumps")
        .join(format!("{}.jsonl", lang.display.replace(' ', "")))
}

/// Another edition's dump: `~/.cache/kaikki/<code>/<name>.jsonl`.
fn edition_dump(code: &str, name: &str) -> PathBuf {
    home()
        .join(".cache/kaikki")
        .join(code)
        .join(format!("{name}.jsonl"))
}

fn cache(lang: &Language) -> PathBuf {
    let file = match lang.spelling.case {
        Some(pairs) if !pairs.is_empty() => {
            let tag: String = pairs
                .iter()
                .map(|&(u, l)| format!("{:x}_{:x}", u32::from(u), u32::from(l)))
                .collect::<Vec<_>>()
                .join("-");
            format!("{}-{tag}.json", lang.name)
        }
        _ => format!("{}.json", lang.name),
    };
    home().join(".cache/flexion/grammar/v2").join(file)
}

/// Extract the language's dumps into its cache (or `to`), printing counts,
/// and words with `examples`.
fn extract_dumps(lang: &Language, to: Option<PathBuf>, examples: bool) -> Result<(), String> {
    let t = Instant::now();
    let script = script::Script::new(&lang.spelling);
    let orthography = script.orthography();
    let main = dump(lang);
    let mut data = extract::extract(lang, &orthography, &main, examples)?;
    let mut dumps = vec![main];
    for (i, e) in lang.editions.iter().enumerate() {
        // An edition left out is another dictionary: fewer words, other numbers.
        let path = edition_dump(e.code, e.dump);
        if !path.exists() {
            return Err(format!(
                "{}: no {} edition dump, which {} also learns from",
                path.display(),
                e.code,
                lang.name
            ));
        }
        extract::add_edition(lang, &orthography, &mut data, i, &path, examples)?;
        dumps.push(path);
    }
    let dumps: Vec<&std::path::Path> = dumps.iter().map(PathBuf::as_path).collect();
    let header = extract::header(lang, &config_source(), &dumps)?;
    let path = to.unwrap_or_else(|| cache(lang));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    extract::write(&path, header, &data)?;
    eprintln!(
        "wrote {} in {:.0}s",
        path.display(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}

/// `cargo xtask extract <language>` with its flags: `--examples` on a
/// language with a sealed list (by `pins`) needs `--custodian` too, refused
/// before a dump is read.
fn extract_command(lang: &Language, parsed: &Flags, pins: &str) -> Result<(), String> {
    let examples = parsed.switches.contains("--examples");
    if examples {
        sealed::examples(lang.name, pins, parsed.switches.contains("--custodian"))?;
    }
    extract_dumps(lang, parsed.values.get("--to").map(PathBuf::from), examples)
}

/// The language's extract without its sealed entries (see
/// [`load_at`]): what every command learns from, scores on and shows.
fn load(lang: &Language) -> Result<Vec<PosData>, String> {
    load_at(lang, &cache(lang), sealed::PINS, &sealed_dir())
}

/// The extract at `path` without the entries its sealed list seals: the
/// list in `dir` its pin in `pins` names, read once and checked (see
/// [`sealed::of`] and [`split_at`]).
fn load_at(
    lang: &Language,
    path: &std::path::Path,
    pins: &str,
    dir: &std::path::Path,
) -> Result<Vec<PosData>, String> {
    let sealed = sealed::of(lang.name, pins, dir)?;
    Ok(split_at(lang, path, sealed.as_ref())?.0)
}

/// The language's whole extract, with its header: only `seal` is given it
/// so.
fn load_extract(lang: &Language) -> Result<(extract::Header, Vec<PosData>), String> {
    extract_at(lang, &cache(lang))
}

/// The whole extract of `lang`'s at `path`, with its header.
fn extract_at(
    lang: &Language,
    path: &std::path::Path,
) -> Result<(extract::Header, Vec<PosData>), String> {
    lang.validate()?;
    let (header, data) = extract::load(lang, &config_source(), path)?;
    if data.len() != lang.parts.len() {
        return Err(format!(
            "{}: cache has {} parts, expected {}",
            path.display(),
            data.len(),
            lang.parts.len()
        ));
    }
    Ok((header, data))
}

/// The extract at `path` split into the entries `sealed` (its list, if it
/// has one) keeps, with the link-only pages that name no sealed key (a
/// sealed family's: the others keep the families whole), and those it seals
/// (see `families::Sealed::split`).
fn split_at(
    lang: &Language,
    path: &std::path::Path,
    sealed: Option<&flexion_train::families::Sealed>,
) -> Result<(Vec<PosData>, Vec<PosData>), String> {
    let (header, mut data) = extract_at(lang, path)?;
    let Some(sealed) = sealed else {
        return Ok((data, Vec::new()));
    };
    let mut pages = Vec::new();
    for d in &mut data {
        pages.push(std::mem::take(&mut d.pages));
    }
    let (mut kept, held) = (sealed.split(&header, data))
        .map_err(|e| format!("{}: {e}; {}", lang.name, sealed::HOW))?;
    let named = |k: &String| sealed.keys.contains(k);
    for (d, mut pages) in kept.iter_mut().zip(pages) {
        pages.retain(|p| !named(&p.key) && !p.links.iter().any(named));
        d.pages = pages;
    }
    Ok((kept, held))
}

/// The sealed lists' directory `--sealed` names, if it does (see
/// [`sealed::dir`]).
static SEALED: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The language's sealed list, read once and checked against its pin; none
/// where it has no pin (a language not shipped).
fn sealed_list(lang: &Language) -> Result<Option<flexion_train::families::Sealed>, String> {
    sealed::of(lang.name, sealed::PINS, &sealed_dir())
}

/// The sealed lists' directory (see [`sealed::dir`]).
fn sealed_dir() -> PathBuf {
    sealed::dir(SEALED.get().map(String::as_str))
}

/// `--sealed=<dir>` again, for a worker, where it was given (`dir`): one
/// argument, whatever the directory's name starts with.
fn sealed_args(dir: Option<&str>) -> Option<String> {
    dir.map(|d| format!("--sealed={d}"))
}

/// Each file's name, with its text, from the configs' source.
macro_rules! configs {
    ($($file:literal),* $(,)?) => {
        &[$(($file, include_str!(concat!("../../crates/flexion-configs/src/", $file)))),*]
    };
}

/// The configs' source, by file name.
const CONFIGS: &[(&str, &str)] = configs![
    "lib.rs",
    "ancient_greek.rs",
    "bulgarian.rs",
    "czech.rs",
    "english.rs",
    "finnish.rs",
    "french.rs",
    "german.rs",
    "italian.rs",
    "latin.rs",
    "old_church_slavonic.rs",
    "polish.rs",
    "romance.rs",
    "russian.rs",
    "sanskrit.rs",
    "spanish.rs",
    "turkish.rs",
    "ukrainian.rs",
];

/// The configs' source, every file of it, which an extract's header hashes
/// (see `extract::made_by`): a hook may call any of it, so a change to any
/// config makes every language's extract stale.
fn config_source() -> String {
    CONFIGS
        .iter()
        .map(|(file, text)| format!("{file}\u{1f}{text}\u{1f}"))
        .collect()
}

/// What `try` does besides learning on its split's training tenths and
/// scoring its test tenth.
#[derive(Debug, Clone)]
struct TryOptions {
    settings: choose::Settings,
    errors: usize,
    quick: bool,
    /// The tenth scored.
    test: u64,
    /// Score k = 1, 2, 3 deterministically sampled forms given even when quick.
    given: bool,
    /// Write every scored form's outcome here (see `outcomes`).
    save: Option<PathBuf>,
    /// Cells to hold out of training (`auto`, or cells by number or name).
    hold: Option<String>,
    /// Percent of the training words kept.
    share: u8,
    /// Percent of each training table's cells taken out.
    thin: u8,
    /// Also the diagnostics of how well the paradigms build words apart
    /// from how well one is chosen (see [`diagnose`]).
    diagnose: bool,
    /// Score a part of speech with fewer than [`POOLED`] words on the
    /// tenths [`POOL`] together (see [`try_language`]).
    pool: bool,
    /// Learn from the main dump's words only, not other editions'.
    main_only: bool,
}

impl Default for TryOptions {
    fn default() -> Self {
        TryOptions {
            settings: choose::Settings::default(),
            errors: 0,
            quick: false,
            test: eval::DEVELOP,
            given: false,
            save: None,
            hold: None,
            share: 100,
            thin: 0,
            diagnose: false,
            pool: false,
            main_only: false,
        }
    }
}

/// A part of speech with fewer words is scored on several development
/// tenths together (`--pool`): about 5,000 held-out words a tenth.
const POOLED: usize = 50_000;

/// The development tenths a small part of speech is scored on together
/// (none the READMEs', none another's sharpness tenth).
const POOL: [u64; 4] = [2, 4, 6, 8];

/// The training words of a part of speech for a `try` (`own`), with
/// `thin` percent of each table's cells taken out.
fn training(own: &[&Lexeme], o: &TryOptions, lemma_cell: Option<usize>) -> Vec<Lexeme> {
    own.iter()
        .map(|&l| {
            let mut l = l.clone();
            if o.thin > 0 {
                let mut e = l.to_entry();
                measure::thin(&mut e, o.thin, lemma_cell);
                l.cells = e.cells;
            }
            l
        })
        .collect()
}

/// What a `try` sees: its split, learning from the training words in the
/// `share` kept, of the main dump where `main_only` (its own, its host
/// words and its marks alike).
fn scope<'c>(corpus: &Corpus<'c>, o: &TryOptions) -> Result<Views<'c>, String> {
    let kept = |l: &Lexeme| measure::kept(&l.key, o.share) && (!o.main_only || l.source == 0);
    Ok(corpus.split(o.test)?.narrow(kept))
}

/// Whether `try --pool` scores the `i`th part on more tenths (see [`POOLED`]).
fn pools(views: &Views<'_>, i: usize) -> bool {
    views.all().own(i).len() < POOLED
}

/// The cells `spec` names: `auto` (every other cell of the default probe's
/// stem group) or `auto-all` (all of it but one witness; see
/// [`measure::default_probe`]), or cells by number (`12`, `12-20`) or name
/// (`perfect 1 sg`, spaces or `_`), separated by commas.
fn held_cells(
    spec: &str,
    names: &[String],
    train: &[flexion_learn::Entry],
    lemma_cell: Option<usize>,
) -> Result<Vec<usize>, String> {
    if spec == "auto" || spec == "auto-all" {
        let groups = measure::stem_groups(train, names.len(), lemma_cell);
        for g in groups.iter().take(4) {
            let cells: Vec<&str> = g
                .cells
                .iter()
                .filter_map(|&c| names.get(c))
                .map(String::as_str)
                .collect();
            println!(
                "  stem group: {} cells, {:.0}% off the lemma's stem: {}",
                g.cells.len(),
                100.0 * g.off,
                abbreviate(&cells, 8)
            );
        }
        let Some((held, kept)) = measure::default_probe(&groups, train, spec == "auto-all") else {
            println!("  no cells share a stem other than the lemma's: none held");
            return Ok(Vec::new());
        };
        let kept: Vec<&str> = kept
            .iter()
            .filter_map(|&c| names.get(c))
            .map(String::as_str)
            .collect();
        println!("  kept in training from the group: {}", kept.join(", "));
        return Ok(held);
    }
    let mut out = Vec::new();
    for item in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let named = names
            .iter()
            .position(|n| n == item || n.replace(' ', "_") == item);
        if let Some(c) = named {
            out.push(c);
        } else if let Some((a, b)) = item.split_once('-') {
            let (a, b): (usize, usize) = (
                a.parse().map_err(|_| format!("bad cell {item}"))?,
                b.parse().map_err(|_| format!("bad cell {item}"))?,
            );
            if let Some(last) = names.len().checked_sub(1)
                && a <= b
            {
                out.extend(a..=b.min(last));
            }
        } else {
            out.push(item.parse().map_err(|_| format!("no cell {item}"))?);
        }
    }
    out.retain(|&c| c < names.len());
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// The first `n` of `items`, and how many more.
fn abbreviate(items: &[&str], n: usize) -> String {
    let shown: Vec<&str> = items.iter().take(n).copied().collect();
    if items.len() > n {
        format!("{}, … ({} more)", shown.join(", "), items.len() - n)
    } else {
        shown.join(", ")
    }
}

/// One line of scores: top-1 (and the rest) of `s`.
fn score_line(label: &str, words: usize, s: &eval::Score) -> String {
    format!(
        "  {label}: {words} words, {} forms, top-1 {:.2}% (letters {:.2}%), top-3 {:.2}%, among the candidates {:.2}%, every cell right {:.2}% of words, reciprocal rank {:.3}, calibration error {:.3}, log loss {:.3} bits/form (total {:.0} bits)",
        s.forms,
        100.0 * s.accuracy(),
        100.0 * s.letters as f64 / s.forms.max(1) as f64,
        100.0 * s.top3_accuracy(),
        100.0 * s.among_accuracy(),
        100.0 * s.whole_words(),
        s.reciprocal_rank(),
        s.calibration_error(),
        s.log_loss(),
        s.bits,
    )
}

fn try_language(lang: &Language, only: Option<&str>, o: &TryOptions) -> Result<(), String> {
    let data = load(lang)?;
    let corpus = Corpus::new(lang, &data)?;
    let mut saved = Vec::new();
    let mut marks = Marks::new();
    let run = scope(&corpus, o)?;
    try_tenth(lang, (&corpus, &run), only, o, true, &mut saved, &mut marks)?;
    // A small part of speech, on more tenths: their outcomes saved together
    // (compare pools them).
    if o.pool {
        for (i, part) in lang.parts.iter().enumerate() {
            if only.is_some_and(|o| o != part.name) || !pools(&run, i) {
                continue;
            }
            for fold in POOL.into_iter().filter(|&f| f != o.test) {
                println!("{} {}: also tenth {fold}", lang.name, part.name);
                let tenth = TryOptions {
                    test: fold,
                    save: None,
                    ..o.clone()
                };
                try_tenth(
                    lang,
                    (&corpus, &scope(&corpus, &tenth)?),
                    Some(part.name),
                    &tenth,
                    false,
                    &mut saved,
                    &mut marks,
                )?;
            }
        }
    }
    if let Some(path) = &o.save {
        std::fs::write(path, saved).map_err(|e| format!("{}: {e}", path.display()))?;
        eprintln!("wrote {}", path.display());
    }
    Ok(())
}

/// The language's marks models per tenth scored: learned on its split's
/// training words, once per tenth, for every part of speech scored on it.
type Marks = std::collections::BTreeMap<u64, Option<flexion_train::marks::LanguageMarks>>;

/// `try` on one tenth (`o.test`), its bundle (a gzip member per part of
/// speech) added to `saved`; its scores printed from the bundle's query.
fn try_tenth(
    lang: &Language,
    (corpus, views): (&Corpus, &Views<'_>),
    only: Option<&str>,
    o: &TryOptions,
    first_pass: bool,
    saved: &mut Vec<u8>,
    models: &mut Marks,
) -> Result<(), String> {
    let (teach, seen) = (views.train(), views.all());
    let settings = o.settings;
    let context = bundle::Context::new(
        o.test,
        views,
        format!(
            "try quick={} given={} share={} thin={} hold={:?} main_only={} pool={}",
            o.quick, o.given, o.share, o.thin, o.hold, o.main_only, o.pool
        ),
    )?;
    let script = script::Script::new(&lang.spelling);
    let stated = script.stated_length.as_str();
    // The language's marks model, from every part of speech's training
    // words.
    let marks = |t: &Teach<'_>| flexion_train::marks(lang, &script.orthography(), t, settings);
    let train_marks = match models.get(&o.test) {
        Some(m) => m.clone(),
        None => {
            let train_marks = marks(teach)?;
            if let Some(m) = &train_marks {
                let checked: Vec<String> = (m.checked.iter())
                    .map(|(part, kind, fixed, broken)| {
                        format!("{part} {kind:?} +{fixed} −{broken}")
                    })
                    .collect();
                let rootless: Vec<String> =
                    m.rootless().map(|(p, k)| format!("{p} {k:?}")).collect();
                let prefixes: Vec<&str> = m.marks.prefixes.iter().map(AsRef::as_ref).collect();
                println!(
                    "  marks: {} rules, {} roots ({} start, {} prefixed [{} prefixes: {}], {} short, {} inner); lemmas the roots spell right and wrong on half the words: {}; no roots for: {}",
                    m.marks.rules.rules.len(),
                    m.marks.roots.len()
                        + m.marks.prefixed.len()
                        + m.marks.short.len()
                        + m.marks.inner.len(),
                    m.marks.roots.len(),
                    m.marks.prefixed.len(),
                    prefixes.len(),
                    prefixes.join(", "),
                    m.marks.short.len(),
                    m.marks.inner.len(),
                    checked.join(", "),
                    if rootless.is_empty() {
                        "none".to_string()
                    } else {
                        rootless.join(", ")
                    }
                );
            }
            models.insert(o.test, train_marks.clone());
            train_marks
        }
    };
    if o.diagnose && train_marks.is_some() {
        length(
            lang,
            teach,
            views.test(),
            &script.orthography(),
            only,
            &train_marks.as_ref().map(|m| m.marks.clone()),
            settings,
        );
    }
    for (i, part) in lang.parts.iter().enumerate() {
        if only.is_some_and(|o| o != part.name) {
            continue;
        }
        let mut shape = flexion_train::shape(lang, part)?;
        let names = cell_names(lang, part)?;
        let mut w = bundle::Writer::new(Vec::new());
        w.run(lang.name, settings, &context)?;
        let mut train = training(teach.own(i), o, shape.lemma_cell);
        let taught = teach.host(lang, part);
        if !taught.is_empty() {
            println!(
                "  learning from {} words of {} too",
                taught.len(),
                part.learns_from.unwrap_or_default()
            );
            train.extend(taught.into_iter().cloned());
        }
        if o.share < 100 || o.thin > 0 {
            println!(
                "  training on {}% of the words ({}), {}% of each table's cells taken out",
                o.share,
                train.len(),
                o.thin
            );
        }
        let held = match &o.hold {
            Some(spec) => held_cells(spec, &names, &extract::to_entries(&train), shape.lemma_cell)?,
            None => Vec::new(),
        };
        if !held.is_empty() {
            let shown: Vec<&str> = held
                .iter()
                .filter_map(|&c| names.get(c))
                .map(String::as_str)
                .collect();
            println!(
                "  held out of training: {} cells: {}",
                held.len(),
                shown.join(", ")
            );
            for l in &mut train {
                for &c in &held {
                    if let Some(f) = l.cells.get_mut(c) {
                        f.clear();
                    }
                }
            }
        }
        let is_held = |c: usize| held.contains(&c);
        let train_entries = extract::to_entries(&train);
        let dev = (!o.quick).then(|| extract::to_entries(views.calibration(lang, part)));
        w.line(&bundle::Line::Part {
            name: part.name.to_string(),
            cells: names.clone(),
            citation: shape.parts.clone(),
            inputs: Some(bundle::Inputs::new(&train_entries, dev.as_deref(), &held)?),
        })?;
        let test: Vec<&Lexeme> = views.test().own(i).to_vec();
        let train_refs: Vec<&Lexeme> = train.iter().collect();
        let test_entries: Vec<flexion_learn::Entry> = test.iter().map(|l| l.to_entry()).collect();
        let test_refs: Vec<&flexion_learn::Entry> = test_entries.iter().collect();
        let t = Instant::now();
        shape.marks = train_marks.as_ref().map(|m| m.of(part.name));
        shape.relatives = flexion_train::relatives(lang, part, teach);
        #[allow(clippy::disallowed_methods)] // `teach`'s words, thinned and held
        let mut learned = learn::learn(script.orthography(), &shape, &train_entries, settings)?;
        let secs = t.elapsed().as_secs_f64();
        // The sharpness, fitted on the dev tenth with the same grammar,
        // which hasn't seen it (as `build` fits it).
        let (sharpness, trust) = if let Some(dev) = dev {
            let dev: Vec<_> = dev.iter().collect();
            eval::fit_sharpness(&learned.grammar, &learned.grammar.orthography, &dev)
                .map_err(|e| e.to_string())?
        } else {
            (flexion::Sharpness::ONE, flexion::Trust::FULL)
        };
        learned.grammar.sharpness = sharpness;
        learned.grammar.trust = trust;
        println!(
            "  sharpness fitted on the dev tenth: {}; trust: regular {}, unsettled {}, unattested {}",
            sharpness.get(),
            trust.of(flexion::Status::Regular),
            trust.of(flexion::Status::Unsettled),
            trust.of(flexion::Status::Unattested)
        );
        let g = &learned.grammar;
        let st = &learned.stats;
        println!(
            "{} {}: {} words → {} paradigms, {} paradigm rules, {} listed words, {} accent patterns, {} irregular forms ({secs:.0}s)",
            lang.name,
            part.name,
            st.words,
            st.paradigms,
            g.paradigm.rules.len(),
            g.paradigm.exceptions.len(),
            st.accent_patterns,
            st.irregular_forms,
        );
        println!("  stages: {}", learned.trace.line());
        let heavy_diagnostics = !o.quick || o.diagnose;
        if heavy_diagnostics {
            let j = &learn::judge(g, &train_entries, &shape.parts);
            let pct = |n: usize| 100.0 * n as f64 / j.forms.max(1) as f64;
            println!(
                "  the dictionary's words through the runtime ({} words, {} forms): wrong from the headword {:.2}%, in full {:.2}%, given the principal parts {:.2}%; {} broken by the given parts{}{}",
                j.words,
                j.forms,
                pct(j.headword),
                pct(j.full),
                pct(j.given),
                j.broken,
                if j.examples.is_empty() { "" } else { ": " },
                j.examples.join("; ")
            );
        }
        let bytes = flexion_train::print::part_bytes(lang, part, &learned)?;
        let total: usize = bytes.iter().map(|b| b.1).sum();
        let shown: Vec<String> = bytes.iter().map(|(f, n)| format!("{f} {n}")).collect();
        println!(
            "  generated bytes {total}: {}; listed: {} by the paradigm choice, {} by relations, {} irregular forms",
            shown.join(", "),
            learned.grammar.paradigm.exceptions.len(),
            learned.stats.relation_listed,
            learned.stats.irregular_forms
        );
        w.line(&bundle::Line::Bytes(bytes.clone()))?;
        let affixed: Vec<String> = g
            .paradigms
            .iter()
            .filter_map(|p| {
                let a = p.affix.as_ref()?;
                let q = g.paradigms.get(usize::from(p.parent?))?;
                Some(format!(
                    "{} = {} + {}/{}",
                    p.name, q.name, a.pattern, a.other
                ))
            })
            .collect();
        if !affixed.is_empty() {
            println!(
                "  paradigms with an affix: {} ({})",
                affixed.len(),
                abbreviate(&affixed.iter().map(String::as_str).collect::<Vec<_>>(), 6)
            );
        }
        println!(
            "  stem slots {}, ending tables {}, listed stems {}",
            g.slots.len(),
            g.tables.len(),
            st.listed_stems
        );
        for s in g.slots.iter() {
            let names: Vec<&str> = s
                .cells
                .iter()
                .filter_map(|&c| shape.names.get(usize::from(c)).map(String::as_str))
                .collect();
            println!(
                "  slot {}: {} cells: {}",
                s.name,
                s.cells.len(),
                names.join(" ")
            );
        }
        for l in &learned.laws {
            println!(
                "  law {l}: {} words ({}), breaks {}",
                l.words,
                l.examples.join(", "),
                l.breaks
            );
        }
        if let Some(p) = &g.prefixes {
            let list: Vec<String> = p
                .prefixes
                .iter()
                .map(|p| {
                    format!(
                        "{} {}+{}/{}",
                        p.letters,
                        p.counts.separable(),
                        p.counts.inseparable(),
                        p.counts.words()
                    )
                })
                .collect();
            println!(
                "  prefixes (separable+inseparable/words): {}",
                list.join(", ")
            );
            println!(
                "  drops: {:?}",
                p.drops
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| !d.is_empty())
                    .collect::<Vec<_>>()
            );
        }
        if !g.spellings.is_empty() {
            println!("  {} spellings listed", g.spellings.len());
        }
        let regular: Vec<&str> = g
            .paradigm
            .rules
            .iter()
            .filter(|r| r.regular)
            .map(|r| r.ending.as_ref())
            .collect();
        println!(
            "  paradigm rules regular: {} of {} (verdicts agree across vocabularies {:.0}%); shortest: {:?}",
            regular.len(),
            g.paradigm.rules.len(),
            100.0 * learned.stability,
            regular
                .iter()
                .filter(|e| e.chars().count() <= 2)
                .take(12)
                .collect::<Vec<_>>()
        );
        let by: Vec<String> = g
            .relations
            .iter()
            .filter(|r| r.from.len() > 1)
            .map(|r| format!("{}←{:?}", r.cell, r.from))
            .collect();
        let changes: usize = g.relations.iter().map(|r| r.changes.len()).sum();
        let rules: usize = g
            .relations
            .iter()
            .filter_map(|r| r.change.as_ref())
            .map(|c| c.rules.len())
            .sum();
        println!(
            "  relations: {} ({changes} changes, {rules} rules); by {}: {}",
            g.relations.len(),
            learned
                .feature
                .and_then(|f| part.inherent.get(f).copied())
                .unwrap_or("-"),
            by.join(" ")
        );
        if !g.heads.is_empty() {
            println!(
                "  words inflect their last part: {}; and {} words alone ({})",
                g.heads
                    .least
                    .map_or("none by its length".to_string(), |l| format!(
                        "of at least {l} letters but {} ({})",
                        g.heads.not.len(),
                        abbreviate(
                            &g.heads.not.iter().map(AsRef::as_ref).collect::<Vec<&str>>(),
                            12
                        )
                    )),
                g.heads.words.len(),
                abbreviate(
                    &g.heads
                        .words
                        .iter()
                        .map(AsRef::as_ref)
                        .collect::<Vec<&str>>(),
                    12
                )
            );
        }
        if let Some(a) = &g.accent {
            println!(
                "  stress: {} classes, {} rules, {} listed",
                a.classes.len(),
                a.class.rules.len(),
                a.class.exceptions.len(),
            );
        }
        let scored = |input| {
            eval::outcomes(
                g,
                &g.orthography,
                stated,
                &test_refs,
                input,
                &learned.seen,
                |c| !is_held(c),
            )
        };
        let headword = scored(eval::Input::Headword);
        let on_training = flexion_train::pipeline::on_training(&train_refs, g, &test);
        let parts = flexion_train::parts(lang, part)?;
        let mut inputs = vec![eval::Input::Headword];
        if !o.quick {
            inputs.push(eval::Input::Full);
        }
        if !o.quick && !part.inherent.is_empty() {
            inputs.push(eval::Input::Features);
        }
        if !parts.is_empty() {
            inputs.push(eval::Input::Citation(&parts));
        }
        if !o.quick || o.given {
            inputs.extend((1..=3).map(eval::Input::Given));
        }
        let cells = flexion_train::cells::Cells::new(lang, part)?;
        w.line(&bundle::Line::Entries {
            own: false,
            entries: bundle::roster(
                corpus,
                &test,
                &test_entries,
                &on_training,
                !o.quick || o.given,
                g.lemma_cell,
            )?,
        })?;
        w.forms(
            bundle::Scope::Headword,
            &g.orthography,
            &test_refs,
            &headword,
        )?;
        // The floor learns from the same words as the grammar, every edition's.
        let main: Vec<&flexion_learn::Entry> = train_entries.iter().collect();
        let floored = match heavy_diagnostics && !test.is_empty() {
            true => eval::floor(&g.orthography, stated, &main, &test_refs, g.lemma_cell),
            false => Vec::new(),
        };
        for f in &floored {
            w.line(&bundle::Line::Floor(*f))?;
        }
        for input in inputs {
            let fresh;
            let out = match input {
                eval::Input::Headword => &headword,
                _ => {
                    fresh = scored(input);
                    w.forms(bundle::Scope::of(input), &g.orthography, &test_refs, &fresh)?;
                    &fresh
                }
            };
            if cells.groups.len() > 1 && !out.is_empty() {
                let (mean, named) = cells.by_block(out);
                println!(
                    "  by block, held-out {:?}: mean {}; {}",
                    bundle::Scope::of(input),
                    mean.map_or("–".to_string(), |m| format!("{:.2}%", 100.0 * m)),
                    flexion_train::report::blocks(&named)
                );
            }
        }
        let mut by_tenth = false;
        if !held.is_empty() {
            let out = eval::outcomes(
                g,
                &g.orthography,
                stated,
                &test_refs,
                eval::Input::Headword,
                &learned.seen,
                is_held,
            );
            let s = eval::Score::of(&out);
            println!(
                "{}",
                score_line("held-out cells, from the headword", s.words, &s)
            );
            w.forms(bundle::Scope::HeldCells, &g.orthography, &test_refs, &out)?;
        }
        if first_pass && flexion_train::pipeline::small(part, test.len()) {
            // A small part of speech is judged on its own words, learned from
            // every word (the split may look at), with a new word's score
            // beside: each left out in turn.
            let edition = |l: &Lexeme| !o.main_only || l.source == 0;
            let (visible, own) = (seen.only(edition), seen.only(|l| l.source == 0));
            let every = visible.part(lang, part);
            let own = own.own(i).to_vec();
            let every_entries = extract::to_entries(every.iter().copied());
            let own_entries: Vec<flexion_learn::Entry> = own.iter().map(|l| l.to_entry()).collect();
            let own_refs: Vec<&flexion_learn::Entry> = own_entries.iter().collect();
            let all_shape = learn::Shape {
                relatives: flexion_train::relatives(lang, part, &visible),
                ..shape.clone()
            };
            #[allow(clippy::disallowed_methods)] // a `Teach`'s words
            let all = learn::learn(script.orthography(), &all_shape, &every_entries, settings)?;
            let reproduced = eval::score(
                &all.grammar,
                &all.grammar.orthography,
                stated,
                &own_refs,
                eval::Input::Headword,
                &all.seen,
            );
            // Like the grammar, the marks model must not have seen a word it
            // is asked: none of their families teaches it (the rest do, as in `build`).
            let asked: std::collections::HashSet<&str> =
                own.iter().map(|l| corpus.family(l)).collect();
            let unasked = learn::Shape {
                marks: marks(&visible.only(|l| !asked.contains(corpus.family(l))))?
                    .map(|m| m.of(part.name)),
                ..shape.clone()
            };
            let (folds, tenths) = corpus.folds(&visible, &own);
            by_tenth = tenths;
            let left = flexion_train::pipeline::left_out(
                script.orthography(),
                stated,
                &unasked,
                (lang, part),
                &folds,
                settings,
            )?;
            let new = eval::Score::of(&left);
            println!(
                "  {}: reproduced {} of {} forms of its {} words; a new word, each {} left out in turn: top-1 {:.2}% of {} forms ({} words)",
                if part.closed() {
                    "a closed class".to_string()
                } else {
                    format!(
                        "fewer than {} held-out words",
                        flexion_train::pipeline::SMALL
                    )
                },
                reproduced.right,
                reproduced.forms,
                own.len(),
                if by_tenth { "tenth" } else { "word" },
                100.0 * new.accuracy(),
                new.forms,
                new.words
            );
            w.line(&bundle::Line::Entries {
                own: true,
                entries: bundle::roster(corpus, &own, &own_entries, &[], false, None)?,
            })?;
            w.forms(bundle::Scope::LeftOut, &g.orthography, &own_refs, &left)?;
        }
        let laws: Vec<String> = learned.laws.iter().map(ToString::to_string).collect();
        w.line(&bundle::Line::Facts(bundle::PartFacts {
            sharpness,
            trust,
            stats: st.clone(),
            laws: laws.clone(),
            rules: g.paradigm.rules.len(),
            exceptions: g.paradigm.exceptions.len(),
            scored_stats: st.clone(),
            scored_laws: laws,
            complete: (0, 0),
            closed: part.closed(),
            citation: !parts.is_empty(),
            features: !part.inherent.is_empty(),
            stated: !stated.is_empty(),
            by_tenth,
            blocks: bundle::blocks(&cells),
        }))?;
        let part_bundle = w.finish()?;
        for f in bundle::facts(part_bundle.as_slice())? {
            print_scores(&f, heavy_diagnostics);
        }
        saved.extend(part_bundle);
        if heavy_diagnostics && !test.is_empty() {
            // The same apart for the words built on a training word, and the
            // rest.
            for (label, want) in [("on a training word", true), ("new roots", false)] {
                let mine: Vec<eval::Outcome> = (headword.iter())
                    .filter(|x| on_training.get(x.word).copied() == Some(want))
                    .cloned()
                    .collect();
                let c = measure::compare(&eval::against_floor(&mine, &floored, |_| true, false));
                println!(
                    "  against the floor, {label}: grammar {:.2}%, floor {:.2}%, {:+.2} ({:+.2} … {:+.2})",
                    100.0 * c.b,
                    100.0 * c.a,
                    100.0 * (c.b - c.a),
                    100.0 * c.low,
                    100.0 * c.high
                );
            }
            floor_cells(&headword, &floored, &names);
        }
        editors::report(lang, part, &learned, &train, &test);
        if o.diagnose {
            diagnose(&learned, &train, &test, settings);
        }
        if o.errors > 0 {
            let mut shown = 0;
            'words: for l in test.iter().step_by(7) {
                let full = flexion::Known {
                    full: true,
                    ..flexion::Known::default()
                };
                let headword = std::env::var_os("HEADWORD").is_some();
                let typed = if headword { &l.lemma } else { &l.full };
                let known = if headword {
                    flexion::Known::default()
                } else {
                    full
                };
                for (cell, fs) in l.cells.iter().enumerate() {
                    let Some(want) = fs.first() else { continue };
                    let c = g.candidates(typed, cell, &known);
                    // No candidate at all is the worst error.
                    if c.first()
                        .is_none_or(|c| !eval::same_form(&g.orthography, &c.form, want))
                    {
                        let top: Vec<String> = c.iter().take(2).map(ToString::to_string).collect();
                        println!(
                            "    {} cell {cell}: want {want}; got {}",
                            l.full,
                            top.join(" | ")
                        );
                        shown += 1;
                        if shown >= o.errors {
                            break 'words;
                        }
                        continue 'words;
                    }
                }
            }
        }
        if heavy_diagnostics {
            let mut seen = std::collections::HashSet::new();
            let train_refs: Vec<&flexion_learn::Entry> = train_entries
                .iter()
                .filter(|l| l.source == 0 && seen.insert(l.key.clone()))
                .take(3000)
                .collect();
            let s = eval::score(
                g,
                &g.orthography,
                stated,
                &train_refs,
                eval::Input::Headword,
                &learned.seen,
            );
            let (all, filled, gaps) = eval::completion(g, &train_refs);
            println!(
                "  attested (sample of {}): top-1 {:.2}%; every cell (the dictionary's or not) has a form in {filled} of {all}, {} gaps{}{}",
                train_refs.len(),
                100.0 * s.accuracy(),
                all - filled,
                if gaps.is_empty() { "" } else { ": " },
                gaps.join(", ")
            );
            // What the runtime reads of the relations, unchanged by pruning the
            // rest: the same words' every answer with the relations whole.
            let whole = flexion::Grammar {
                relations: std::borrow::Cow::Borrowed(&learned.unpruned),
                ..g.clone()
            };
            let known = flexion::Known::default();
            let answers = |g: &flexion::Grammar<'_, u16, u16, u8>, l: &flexion_learn::Entry| {
                g.table(&l.lemma, &known)
                    .into_iter()
                    .map(|c| {
                        c.into_iter()
                            .map(|c| (c.form, c.probability))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            };
            let (mut changed, mut first) = (0, 0);
            for l in &train_refs {
                let (a, b) = (answers(g, l), answers(&whole, l));
                if a != b {
                    changed += 1;
                    let firsts = |t: &[Vec<(String, f32)>]| -> Vec<Option<String>> {
                        t.iter().map(|c| c.first().map(|x| x.0.clone())).collect()
                    };
                    first += usize::from(firsts(&a) != firsts(&b));
                }
            }
            println!(
                "  relations pruned: {changed} of {} training words' answers changed, {first} of them a first answer",
                train_refs.len()
            );
        }
    }
    Ok(())
}

/// A part of speech's scores in `try`, from its bundle's query; against the
/// floor when `floor`.
fn print_scores(f: &bundle::Facts, floor: bool) {
    let s = &f.headword;
    let pct = |(f, r): (usize, usize)| 100.0 * r as f64 / f.max(1) as f64;
    if f.held_out == 0 {
        println!("  no held-out words: no score (–)");
    } else if floor {
        println!(
            "  floor {:.2}% (unseen cells {:.2}%); seen cells {:.2}% ({}), unseen cells {:.2}% ({})",
            100.0 * f.floor.0,
            100.0 * f.floor.1,
            pct(s.seen),
            s.seen.0,
            pct(s.unseen),
            s.unseen.0
        );
        let c = &f.against_floor;
        println!(
            "  against the floor (letters, same forms): {:+.2} ({:+.2} … {:+.2}), {} words better, {} worse, sign p {:.2e}",
            100.0 * (c.b - c.a),
            100.0 * c.low,
            100.0 * c.high,
            c.better,
            c.worse,
            c.p
        );
        if let Some((compatible, c)) = &f.compatible {
            // A second score, never more right forms: see `eval::TableLength`.
            println!(
                "  compatible with stated length (a second score; top-1 stays the score): top-1 {:.2}% (strictly {:.2}%), floor {:.2}% (strictly {:.2}%); against the floor {:+.2} ({:+.2} … {:+.2}), {} words better, {} worse, sign p {:.2e}",
                100.0 * s.compatible_accuracy(),
                100.0 * s.accuracy(),
                100.0 * compatible,
                100.0 * f.floor.0,
                100.0 * (c.b - c.a),
                100.0 * c.low,
                100.0 * c.high,
                c.better,
                c.worse,
                c.p
            );
        }
    }
    if f.held_out > 0 {
        if f.phrases.forms > 0 {
            println!(
                "  phrases (the dictionary writes with a space): top-1 {:.2}% of {} forms",
                100.0 * f.phrases.accuracy(),
                f.phrases.forms
            );
        }
        println!(
            "  top-1 {:.2}% ({:.2} … {:.2}); any listed form {:.2}%; homograph ceiling {:.2}%; lemma spelling {:.2}% ({}); on a training word {:.2}% ({} words), new root {:.2}% ({} words)",
            100.0 * s.accuracy(),
            100.0 * f.interval.0,
            100.0 * f.interval.1,
            100.0 * s.any_accuracy(),
            100.0 * f.ceiling,
            pct(s.lemma),
            s.lemma.0,
            100.0 * f.on_training.accuracy(),
            f.on_training.words,
            100.0 * f.new_root.accuracy(),
            f.new_root.words,
        );
    }
    let given = (f.given.iter().enumerate()).map(|(k, s)| (bundle::Scope::Given(k + 1), Some(s)));
    let scores = [
        (bundle::Scope::Headword, Some(s)),
        (bundle::Scope::Full, Some(&f.full)),
        (bundle::Scope::Features, f.features.as_ref()),
        (bundle::Scope::Citation, f.citation.as_ref()),
    ];
    for (scope, s) in scores.into_iter().chain(given) {
        let Some(s) = s.filter(|s| s.words > 0) else {
            continue;
        };
        println!("{}", score_line(&format!("held-out {scope:?}"), s.words, s));
        if f.grammar.stated {
            println!(
                "    compatible with stated length: {:.2}%",
                100.0 * s.compatible_accuracy()
            );
        }
        println!("    errors: {}", s.census());
        let bins: Vec<String> = (s.bins.iter())
            .filter(|b| b.0 > 0)
            .map(|&(n, r, p)| format!("{:.2}→{:.2} ({n})", p / n as f64, r as f64 / n as f64))
            .collect();
        println!("    stated → right: {}", bins.join(", "));
    }
}

/// The cells where the grammar and the floor differ beyond chance (their
/// paired 95% interval leaves out 0), largest gap first, at most twenty.
fn floor_cells(out: &[eval::Outcome], floored: &[eval::FloorOutcome], names: &[String]) {
    let floor: std::collections::HashMap<(usize, usize), bool> = floored
        .iter()
        .map(|f| ((f.word, f.cell), f.right))
        .collect();
    let mut by_cell: Vec<Vec<measure::Paired>> = vec![Vec::new(); names.len()];
    for o in out {
        if let (Some(&right), Some(words)) = (floor.get(&(o.word, o.cell)), by_cell.get_mut(o.cell))
        {
            words.push(measure::Paired {
                forms: 1,
                a: usize::from(right),
                b: usize::from(o.letters),
            });
        }
    }
    let mut cells: Vec<(usize, measure::Comparison)> = by_cell
        .iter()
        .enumerate()
        .filter(|(_, words)| words.iter().any(|w| w.a != w.b))
        .map(|(cell, words)| (cell, measure::compare(words)))
        .filter(|(_, c)| c.low > 0.0 || c.high < 0.0)
        .collect();
    cells.sort_by(|(_, x), (_, y)| (x.b - x.a).total_cmp(&(y.b - y.a)));
    if cells.is_empty() {
        println!("    no cell differs from the floor beyond chance");
    }
    for (cell, c) in cells.iter().take(20) {
        println!(
            "    cell {cell} {}: grammar {:.2}%, floor {:.2}%, {:+.2} ({:+.2} … {:+.2}), {} forms",
            names.get(*cell).map_or("", String::as_str),
            100.0 * c.b,
            100.0 * c.a,
            100.0 * (c.b - c.a),
            100.0 * c.low,
            100.0 * c.high,
            c.forms
        );
    }
}

/// What a sweep runs: a quick `try` of each language, saved in `dir`.
struct Sweep {
    dir: PathBuf,
    /// On the READMEs' tenth.
    last: bool,
    diagnose: bool,
    pool: bool,
}

/// Build child worker arguments for `sweep`, prefixing dash-leading paths with
/// `./` so the child parser does not treat them as flags.
fn sweep_worker_args(run: &Sweep, lang: &str, sealed: Option<&str>) -> Vec<String> {
    let raw = run.dir.to_string_lossy();
    let safe_dir = if raw.starts_with('-') {
        format!("./{raw}")
    } else {
        raw.into_owned()
    };
    let flags = [
        ("--final", run.last),
        ("--diagnose", run.diagnose),
        ("--pool", run.pool),
    ];
    ["sweep", safe_dir.as_str(), "--one", lang]
        .into_iter()
        .chain(flags.iter().filter(|f| f.1).map(|f| f.0))
        .map(str::to_string)
        .chain(sealed_args(sealed))
        .collect()
}

/// Shipped sweep languages, filtered by `--only a,b` when given.
fn sweep_languages(only: Option<&str>) -> Result<Vec<&'static str>, String> {
    let mut langs: Vec<&'static str> = flexion_configs::all().into_iter().map(|l| l.name).collect();
    if let Some(csv) = only {
        let mut want: BTreeSet<&str> = csv.split(',').collect();
        langs.retain(|l| want.remove(l));
        if let Some(unknown) = want.into_iter().next() {
            return Err(format!("not a sweep language: {unknown}"));
        }
    }
    Ok(langs)
}

/// `cargo xtask sweep <dir>`: a quick `try` of `langs`, `lanes` at once
/// (see [`lanes::run`]), each run's outcomes saved in `dir` as
/// `<language>.jsonl.gz` (a bundle, see `flexion_train::bundle`), its
/// output as `<language>.log`, and its seconds and peak memory in
/// `dir/summary.tsv`.
fn sweep(
    run: &Sweep,
    langs: &[&'static str],
    lanes: usize,
    wrap: Option<&str>,
) -> Result<(), String> {
    let dir = &run.dir;
    let minutes: f64 = langs
        .iter()
        .map(|l| lanes::cost(l, lanes::Kind::Try).0)
        .sum();
    eprintln!(
        "sweeping {} languages, about {minutes:.0} minutes of runs on {lanes} lanes",
        langs.len()
    );
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // A failed or interrupted sweep must not inherit an earlier complete summary.
    let summary = dir.join("summary.tsv");
    std::fs::write(&summary, "language\tseconds\tpeak MB\n").map_err(|e| e.to_string())?;
    std::fs::write(dir.join("languages.txt"), langs.join("\n")).map_err(|e| e.to_string())?;
    let jobs = langs
        .iter()
        .map(|&lang| lanes::Job {
            lang,
            args: sweep_worker_args(run, lang, SEALED.get().map(String::as_str)),
            log: dir.join(format!("{lang}.log")),
        })
        .collect();
    // Each language's row, in the languages' order whatever order they end in.
    let mut rows: Vec<(usize, String)> = Vec::new();
    lanes::run(jobs, lanes::Kind::Try, lanes, wrap, |lang, ok| {
        if !ok {
            return;
        }
        let path = dir.join(format!("{lang}.row"));
        let row = match std::fs::read_to_string(&path) {
            Ok(row) => row,
            Err(e) => return eprintln!("{}: {e}", path.display()),
        };
        let _ = std::fs::remove_file(&path);
        rows.push((langs.iter().position(|l| *l == lang).unwrap_or(0), row));
        rows.sort();
    })?;
    if rows.len() != langs.len() {
        return Err("missing sweep results".into());
    }
    let text: String = std::iter::once("language\tseconds\tpeak MB\n")
        .chain(rows.iter().map(|r| r.1.as_str()))
        .collect();
    std::fs::write(&summary, text).map_err(|e| format!("{}: {e}", summary.display()))
}

/// One language of a sweep, in the process the sweep started for it
/// (`sweep <dir> --one <language>`): its outcomes in `dir/<language>.jsonl.gz`, its
/// seconds and peak memory in `dir/<language>.row` for the sweep's summary.
fn sweep_one(run: &Sweep, lang: &Language) -> Result<(), String> {
    let options = TryOptions {
        quick: true,
        test: if run.last { eval::TEST } else { eval::DEVELOP },
        save: Some(run.dir.join(format!("{}.{}", lang.name, outcomes::RUN))),
        diagnose: run.diagnose,
        pool: run.pool,
        ..TryOptions::default()
    };
    flexion_train::trace::reset_peak();
    let t = Instant::now();
    try_language(lang, None, &options)?;
    let secs = t.elapsed().as_secs_f64();
    let peak = flexion_train::trace::peak_mb().unwrap_or(0);
    eprintln!("{}: {secs:.0}s, peak {peak} MB", lang.name);
    let path = run.dir.join(format!("{}.row", lang.name));
    std::fs::write(&path, format!("{}\t{secs:.0}\t{peak}\n", lang.name))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// How well the paradigms build words apart from how well the grammar
/// chooses one: each held-out word against the paradigm that builds the
/// most of its forms (an oracle, reading the answers); the words the
/// paradigm choice lists though its rules give a paradigm that builds them
/// alike; and how well a classifier with many more cues than the rules
/// tells the best paradigm, with each kind of cue left out.
fn diagnose(
    learned: &learn::Learned<'_>,
    train: &[Lexeme],
    test: &[&Lexeme],
    settings: choose::Settings,
) {
    use flexion_train::ceiling::{self, Example};
    let g = &learned.grammar;
    let o = &g.orthography;
    let test_entries: Vec<flexion_learn::Entry> = test.iter().map(|l| l.to_entry()).collect();
    let test_refs: Vec<&flexion_learn::Entry> = test_entries.iter().collect();
    let oracle = eval::oracle(g, &test_refs);
    let sum = |f: &dyn Fn(&eval::Oracle) -> usize| oracle.iter().map(f).sum::<usize>();
    let forms = sum(&|x| x.forms).max(1) as f64;
    let chosen_best = oracle
        .iter()
        .filter(|x| x.chosen.is_some_and(|c| x.best.contains(&c)))
        .count();
    println!(
        "  diagnosis ({} held-out words, typed in full, letters): the grammar {:.2}%, the paradigm building the most {:.2}%; the grammar's paradigm is that one for {:.2}% of words",
        oracle.len(),
        100.0 * sum(&|x| x.grammar) as f64 / forms,
        100.0 * sum(&|x| x.oracle) as f64 / forms,
        100.0 * chosen_best as f64 / oracle.len().max(1) as f64,
    );
    let (tied, listed) = eval::ties(g);
    println!(
        "    words the choice lists whose rules' paradigm builds them alike: {tied} of {listed}"
    );
    // The classifier: learned on the training words with the paradigms the
    // grammar gives them, scored on the held-out words' best paradigms (of
    // words typed alike, none).
    let known = flexion::Known {
        full: true,
        ..flexion::Known::default()
    };
    let mut seen = std::collections::HashSet::new();
    let step = train.len().div_ceil(40_000).max(1);
    let labelled: Vec<(&Lexeme, usize)> = train
        .iter()
        .filter(|l| l.source == 0 && seen.insert(l.key.clone()))
        .step_by(step)
        .filter_map(|l| Some((l, usize::from(g.readings(&l.full, &known).first()?.value))))
        .collect();
    fn example<'l>(o: &flexion::Orthography<'_>, l: &'l Lexeme) -> Example<'l> {
        Example {
            key: &l.key,
            vowels: o.vowel_count(&l.key),
            inherent: &l.inherent,
        }
    }
    let train_examples: Vec<(Example<'_>, usize)> =
        labelled.iter().map(|&(l, p)| (example(o, l), p)).collect();
    let mut count: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for l in test {
        *count.entry(l.key.as_str()).or_default() += 1;
    }
    let held: Vec<(&eval::Oracle, &Lexeme)> = oracle
        .iter()
        .filter_map(|x| Some((x, *test.get(x.word)?)))
        .filter(|(x, l)| !x.best.is_empty() && count.get(l.key.as_str()) == Some(&1))
        .collect();
    let test_examples: Vec<(Example<'_>, ceiling::Held<'_>)> = held
        .iter()
        .map(|(x, l)| {
            let held = ceiling::Held {
                best: &x.best,
                built: &x.built,
                forms: x.forms,
            };
            (example(o, l), held)
        })
        .collect();
    let rules = (
        held.iter()
            .filter(|(x, _)| x.chosen.is_some_and(|c| x.best.contains(&c)))
            .count() as f64
            / held.len().max(1) as f64,
        held.iter()
            .filter_map(|(x, _)| x.built.get(x.chosen?))
            .sum::<usize>() as f64
            / held.iter().map(|(x, _)| x.forms).sum::<usize>().max(1) as f64,
    );
    let pair = |(w, f): (f64, f64)| format!("{:.2}% / {:.2}%", 100.0 * w, 100.0 * f);
    let all = ceiling::score(&train_examples, &test_examples, None);
    let without: Vec<String> = ceiling::CUES
        .iter()
        .map(|&cue| {
            let s = ceiling::score(&train_examples, &test_examples, Some(cue));
            format!("{cue:?} {}", pair(s))
        })
        .collect();
    println!(
        "    best paradigm told ({} words; words / forms): by the rules {}, by a classifier with every cue {}; without each: {}",
        held.len(),
        pair(rules),
        pair(all),
        without.join(", ")
    );
    per_slot(g, &labelled, &held, settings);
    // How much of the paradigm choice's probability the readings the
    // runtime builds keep, by how many it keeps; and a table's time.
    let readings: Vec<Vec<f32>> = held
        .iter()
        .map(|(_, l)| {
            let r = g.readings(&l.full, &flexion::Known::default());
            r.iter().map(|r| r.probability).collect()
        })
        .collect();
    let kept: Vec<String> = [4, 8, 16]
        .iter()
        .map(|&k| {
            let mass: f64 = readings
                .iter()
                .map(|r| {
                    let all: f32 = r.iter().sum();
                    f64::from(r.iter().take(k).sum::<f32>() / all.max(f32::MIN_POSITIVE))
                })
                .sum::<f64>()
                / readings.len().max(1) as f64;
            format!("{k}: {:.2}%", 100.0 * mass)
        })
        .collect();
    let t = Instant::now();
    for (_, l) in &held {
        std::hint::black_box(g.table(&l.lemma, &flexion::Known::default()));
    }
    println!(
        "    the paradigm choice's probability in its likeliest readings: {}; {:.0} µs a table (keeping {})",
        kept.join(", "),
        t.elapsed().as_secs_f64() * 1e6 / held.len().max(1) as f64,
        flexion::READINGS,
    );
}

/// Whether choosing each stem slot's endings apart (Polish `Ciąg` and
/// `Język`, products of a singular and a plural choice) would build more
/// forms: per slot, each paradigm's patterns in the slot's cells are its
/// class there; the trainer's rules learned per slot on the training words'
/// classes, each word's slots told apart and built as a paradigm of each
/// class builds them (cells in no slot as its paradigm's), against the
/// rules choosing whole paradigms, on the forms of the held-out words.
fn per_slot(
    g: &flexion::Grammar<'_, u16, u16, u8>,
    labelled: &[(&Lexeme, usize)],
    held: &[(&eval::Oracle, &Lexeme)],
    settings: choose::Settings,
) {
    let o = &g.orthography;
    let slots: Vec<Vec<usize>> = (g.slots.iter())
        .map(|s| s.cells.iter().map(|&c| usize::from(c)).collect())
        .collect();
    if slots.len() < 2 {
        return;
    }
    // Per slot: each paradigm's class, and per class the paradigm that
    // first has it.
    let mut class_of: Vec<Vec<u16>> = Vec::new();
    let mut shown_by: Vec<Vec<usize>> = Vec::new();
    for cells in &slots {
        let mut seen: Vec<Vec<Option<String>>> = Vec::new();
        let mut by: Vec<usize> = Vec::new();
        let classes = (0..g.paradigms.len())
            .map(|p| {
                let mine: Vec<Option<String>> = (cells.iter())
                    .map(|&c| {
                        g.paradigms
                            .get(p)?
                            .pattern(&g.paradigms, c)
                            .map(|x| x.to_string())
                    })
                    .collect();
                let at = seen.iter().position(|s| *s == mine).unwrap_or_else(|| {
                    seen.push(mine);
                    by.push(p);
                    seen.len() - 1
                });
                u16::try_from(at).unwrap_or(u16::MAX)
            })
            .collect();
        class_of.push(classes);
        shown_by.push(by);
    }
    let anchored = |key: &str| format!("{}{key}", flexion::WORD_END);
    let choices: Vec<flexion::Choice<'_, u16>> = class_of
        .iter()
        .map(|classes| {
            let examples: Vec<(String, u16)> = labelled
                .iter()
                .filter_map(|&(l, p)| Some((anchored(&l.key), *classes.get(p)?)))
                .collect();
            choose::learn(&examples, settings, |_, _| true)
        })
        .collect();
    let in_slot: Vec<bool> = (0..g.cells)
        .map(|c| slots.iter().any(|s| s.contains(&c)))
        .collect();
    let (mut whole, mut apart, mut forms) = (0, 0, 0);
    for (x, l) in held {
        let wanted: Vec<Option<String>> = (l.cells.iter().enumerate())
            .map(|(cell, fs)| {
                let want = fs.first()?;
                (!eval::typed_back(o, g.lemma_cell, cell, want, &l.full))
                    .then(|| o.read(want).letters)
            })
            .collect();
        let right = |p: usize, cells: &dyn Fn(usize) -> bool| -> usize {
            let built = g.built_as(&l.full, p);
            (wanted.iter().zip(&built).enumerate())
                .filter(|(c, (w, b))| {
                    cells(*c) && w.is_some() && b.first().map(|f| o.read(f).letters) == **w
                })
                .count()
        };
        let Some(chosen) = x.chosen else { continue };
        forms += x.forms;
        whole += x.built.get(chosen).copied().unwrap_or(0);
        apart += right(chosen, &|c| !in_slot.get(c).copied().unwrap_or(false));
        for ((cells, choice), by) in slots.iter().zip(&choices).zip(&shown_by) {
            let class = choice.read(&anchored(&l.key), g.smoothing, |_| true);
            let p = class
                .first()
                .and_then(|r| by.get(usize::from(r.value)))
                .copied()
                .unwrap_or(chosen);
            apart += right(p, &|c| cells.contains(&c));
        }
    }
    let share = |n: usize| 100.0 * n as f64 / forms.max(1) as f64;
    let classes: Vec<String> = (slots.iter().zip(&shown_by))
        .map(|(s, by)| format!("{} cells, {} classes", s.len(), by.len()))
        .collect();
    println!(
        "    each slot chosen apart ({}; {} paradigms): forms right {:.2}%, the paradigms chosen whole {:.2}%",
        classes.join("; "),
        g.paradigms.len(),
        share(apart),
        share(whole),
    );
}

/// How much of the lemmas' vowel length their letters tell (see
/// [`flexion_train::length`]): per part of speech, the held-out lemmas
/// spelled right by the marks rules and by a classifier with many more cues,
/// with each kind left out; the words whose key the dictionary spells two
/// ways, and those it writes with no mark, apart.
#[allow(clippy::too_many_arguments)]
fn length(
    lang: &Language,
    teach: &Teach<'_>,
    held: &flexion_train::corpus::Held<'_>,
    o: &flexion::Orthography<'_>,
    only: Option<&str>,
    marks: &Option<flexion::Marks<'static>>,
    settings: flexion_train::choose::Settings,
) {
    use flexion_train::length::{CUES, Model, Spelled};
    let Some(marks) = marks else { return };
    let mut all: Vec<(String, String, &str, bool)> = Vec::new();
    for (i, part) in lang.parts.iter().enumerate() {
        let Ok(shape) = flexion_train::shape(lang, part) else {
            continue;
        };
        let words = (teach.own(i).iter().map(|&l| (l, false)))
            .chain(held.own(i).iter().map(|&l| (l, true)));
        for (l, test) in words {
            let letters = learn::spelled(o, shape.lemma_cell, &l.full, &l.cells);
            all.push((o.key(&letters), letters, part.name, test));
        }
    }
    all.sort();
    all.dedup();
    let mut spellings: std::collections::HashMap<&str, std::collections::BTreeSet<&str>> =
        std::collections::HashMap::new();
    for (k, l, _, _) in &all {
        spellings.entry(k).or_default().insert(l);
    }
    fn spelled<'a>((k, l, p, _): &'a (String, String, &'a str, bool)) -> Spelled<'a> {
        Spelled {
            key: k,
            letters: l,
            part: p,
        }
    }
    let train: Vec<Spelled<'_>> = all.iter().filter(|w| !w.3).map(spelled).collect();
    let model = Model::learn(o, &train);
    for part in &lang.parts {
        if only.is_some_and(|o| o != part.name) {
            continue;
        }
        let test: Vec<Spelled<'_>> = all
            .iter()
            .filter(|w| w.3 && w.2 == part.name)
            .map(spelled)
            .collect();
        let group = |w: &Spelled<'_>| {
            if spellings.get(w.key).is_some_and(|s| s.len() > 1) {
                0
            } else if w.letters == w.key {
                1
            } else {
                2
            }
        };
        let rules = flexion::Marks {
            roots: Vec::new().into(),
            prefixed: Vec::new().into(),
            short: Vec::new().into(),
            inner: Vec::new().into(),
            prefixes: Vec::new().into(),
            ..marks.clone()
        };
        // Words right, and errors by group.
        let score = |spell: &dyn Fn(&Spelled<'_>) -> String| {
            let mut right = 0;
            let mut wrong = [0; 3];
            for w in &test {
                if spell(w) == w.letters {
                    right += 1;
                } else if let Some(n) = wrong.get_mut(group(w)) {
                    *n += 1;
                }
            }
            (100.0 * f64::from(right) / test.len().max(1) as f64, wrong)
        };
        let by_rules = score(&|w| flexion::restore(o, &rules, settings.smoothing, w.key, w.key).0);
        let every = score(&|w| model.spell(o, w, None));
        let with_roots = score(&|w| flexion::restore(o, marks, settings.smoothing, w.key, w.key).0);
        let (roots, bytes) = (
            marks.roots.len() + marks.prefixed.len() + marks.short.len() + marks.inner.len(),
            flexion::Root::ALL
                .into_iter()
                .flat_map(|kind| marks.table(kind))
                .map(|r| r.0.len() + 13)
                .sum::<usize>(),
        );
        // The letters a root writes, and those right.
        let mut decided = (0, 0);
        let mut kinds = flexion::Root::ALL.map(|kind| (kind, 0, 0));
        for w in &test {
            for (n, v) in w.letters.chars().enumerate() {
                if let Some((kind, r)) = marks.root(w.key, n) {
                    decided.0 += 1;
                    decided.1 += usize::from(r == v);
                    for k in kinds.iter_mut().filter(|k| k.0 == kind) {
                        k.1 += 1;
                        k.2 += usize::from(r == v);
                    }
                }
            }
        }
        let kinds: Vec<String> = (kinds.iter())
            .map(|(kind, n, right)| format!("{kind:?} {right} of {n}"))
            .collect();
        let without: Vec<String> = CUES
            .iter()
            .map(|&cue| format!("{cue:?} {:.2}%", score(&|w| model.spell(o, w, Some(cue))).0))
            .collect();
        let groups = [0, 1, 2].map(|g| test.iter().filter(|w| group(w) == g).count());
        println!(
            "  {} lemma spelling ({} held-out words; {} spelled two ways, {} with no mark): the marks rules {:.2}%, a classifier with every cue {:.2}%; without each: {}; errors (two ways / no mark / the rest): rules {:?}, classifier {:?}; the rules with roots {:.2}% ({:?}; {roots} roots listed, {bytes} bytes; {} of {} letters roots write right: {})",
            part.name,
            test.len(),
            groups[0],
            groups[1],
            by_rules.0,
            every.0,
            without.join(", "),
            by_rules.1,
            every.1,
            with_roots.0,
            with_roots.1,
            decided.1,
            decided.0,
            kinds.join(", "),
        );
    }
}

/// Each cell's name: its group and its values' short names (`present 1 sg`).
fn cell_names(
    lang: &Language,
    part: &flexion_train::spec::PartOfSpeech,
) -> Result<Vec<String>, String> {
    let cells = flexion_train::cells::Cells::new(lang, part)?;
    let mut names = vec![String::new(); cells.total];
    for g in &cells.groups {
        for cell in g.offset..g.offset + g.len() {
            let values: Vec<&str> = g
                .features
                .iter()
                .zip(g.values(cell))
                .filter_map(|(f, v)| f.values.get(v).map(|v| v.short))
                .collect();
            if let Some(slot) = names.get_mut(cell) {
                *slot = std::iter::once(g.name)
                    .chain(values)
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
    }
    Ok(names)
}

/// Show what was learned for one part of speech: the commonest paradigms and
/// stress patterns, and a sample of the irregular forms.
fn inspect(
    lang: &Language,
    pos: &str,
    word: Option<(&str, bool)>,
    holdout: Option<u64>,
) -> Result<(), String> {
    let data = load(lang)?;
    let corpus = Corpus::new(lang, &data)?;
    let script = script::Script::new(&lang.spelling);
    let pi = lang
        .parts
        .iter()
        .position(|p| p.name == pos)
        .ok_or("no such part of speech")?;
    let part = lang.parts.get(pi).ok_or("part")?;
    let settings = choose::Settings::default();
    // Learned from only the words the split teaches.
    let views = corpus.split(holdout.unwrap_or(eval::TEST))?;
    let teach = holdout.map_or(views.all(), |_| views.train());
    let marks = flexion_train::marks(lang, &script.orthography(), teach, settings)?;
    let learned = flexion_train::learn_part(
        lang,
        part,
        teach,
        script.orthography(),
        marks.as_ref(),
        settings,
    )?;
    let g = &learned.grammar;
    if let Some((words, given)) = word {
        for word in words.split(',') {
            println!("{word}");
            let key = script
                .orthography()
                .key(&script.orthography().read(word).letters);
            // None a `--holdout` split may not see, so that a word of it is
            // predicted from the text typed alone.
            let entries: Vec<_> = (corpus.shown(pi, &views))
                .filter(|l| l.key == key)
                .collect();
            let listed: Vec<String> = entries.iter().map(|l| format!("{:?}", l.cells)).collect();
            println!("dictionary: {listed:?}");
            // The first entry spelled so is the one scored; with `--parts`,
            // its principal parts are given too.
            let entry = entries.first();
            let parts = if given {
                flexion_train::parts(lang, part)?
            } else {
                Vec::new()
            };
            let forms: Vec<(usize, &str)> = parts
                .iter()
                .filter_map(|&c| Some((c, entry?.cells.get(c)?.first()?.as_str())))
                .collect();
            let names = cell_names(lang, part)?;
            let headword = entry.map_or(word, |l| l.lemma);
            let full = entry.map_or(word, |l| l.full);
            println!(
                "entry: headword {headword}, in full {full}, held out {}; given: {}",
                entry.is_some_and(|l| holdout
                    .is_some_and(|t| { [t, flexion_train::corpus::dev_of(t)].contains(&l.tenth) })),
                forms
                    .iter()
                    .map(|(c, f)| format!("{} {f}", names.get(*c).map_or("?", String::as_str)))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            println!(
                "paradigm readings: {:?}",
                g.paradigm
                    .read_cued(
                        &format!("{}{key}", flexion::WORD_END),
                        g.orthography.vowels,
                        g.smoothing,
                        |_| true,
                    )
                    .iter()
                    .take(3)
                    .map(|r| (
                        g.paradigms
                            .get(usize::from(r.value))
                            .map(|p| p.name.to_string()),
                        r.probability
                    ))
                    .collect::<Vec<_>>()
            );
            if let Some(a) = &g.accent {
                for r in a.class.read(&key, g.smoothing, |_| true).iter().take(4) {
                    let class = a.class_of(r.value);
                    let places: String = class
                        .and_then(|c| a.pattern_of(c))
                        .map(|p| {
                            p.places
                                .split('\t')
                                .filter_map(|x| x.parse().ok())
                                .map(place_letter)
                                .collect()
                        })
                        .unwrap_or_default();
                    println!(
                        "stress class {:?} vowel {:?} {places}: {:.2} (rule -{} {:?})",
                        r.value,
                        class.map(|c| c.vowel),
                        r.probability,
                        r.rule.map_or("", |x| x.ending.as_ref()),
                        r.rule
                            .map(|x| x.counts.iter().take(4).cloned().collect::<Vec<_>>())
                    );
                }
            }
            // Both tables as `try` scores them: from the headword, and with
            // the principal parts given (typed in full).
            let from_headword = g.table(headword, &flexion::Known::default());
            let known = flexion::Known {
                forms: &forms,
                full: true,
                ..flexion::Known::default()
            };
            let with_parts = given.then(|| g.table(full, &known));
            let o = &g.orthography;
            for cell in 0..g.cells {
                let gold: &[String] = entry
                    .and_then(|l| l.cells.get(cell))
                    .map_or(&[], Vec::as_slice);
                let mark = |table: &[Vec<flexion::Candidate<'_>>]| {
                    let top = table.get(cell).and_then(|c| c.first());
                    let verdict = eval::verdict(o, top.map(|t| t.form.as_str()), gold);
                    let shown: Vec<String> = table
                        .get(cell)
                        .map(|c| c.iter().take(3).map(ToString::to_string).collect())
                        .unwrap_or_default();
                    format!("[{verdict:?}] {}", shown.join(" | "))
                };
                let name = names.get(cell).map_or("", String::as_str);
                println!("cell {cell} ({name}): dictionary {gold:?}");
                println!("    from the headword {}", mark(&from_headword));
                // A gap: the way the likeliest paradigm would build the cell.
                if from_headword.get(cell).is_none_or(Vec::is_empty) {
                    let paradigm = g
                        .readings(headword, &flexion::Known::default())
                        .first()
                        .and_then(|r| g.paradigms.get(usize::from(r.value)));
                    let mut chain = Vec::new();
                    let mut c = cell;
                    for _ in 0..6 {
                        let own = paradigm.and_then(|p| p.own(c));
                        let relation = g.relation(c);
                        chain.push(format!(
                            "{c} {own:?} {}",
                            relation.map_or("no relation".to_string(), |r| format!(
                                "from {:?}{}",
                                r.from,
                                if r.listed { " (listed)" } else { "" }
                            ))
                        ));
                        match relation.and_then(flexion::Relation::source) {
                            Some(from) if !matches!(own, Some(flexion::Form::Pattern(_))) => {
                                c = from;
                            }
                            _ => break,
                        }
                    }
                    println!("    gap: {}", chain.join("; "));
                }
                if let Some(t) = &with_parts {
                    println!("    principal parts given {}", mark(t));
                }
            }
        }
        return Ok(());
    }
    let total: u32 = g.paradigms.iter().map(|p| p.words).sum();
    let mut cum = 0u32;
    for (i, p) in g.paradigms.iter().enumerate().take(40) {
        cum += p.words;
        println!(
            "{:4} {:6} {:5.1}% {:16} {} | {}",
            i,
            p.words,
            100.0 * f64::from(cum) / f64::from(total.max(1)),
            p.name,
            p.lemma,
            p.table.replace('\t', " ")
        );
    }
    let singles = g.paradigms.iter().filter(|p| p.words == 1).count();
    println!("paradigms {}, with one word {singles}", g.paradigms.len());
    if let Some(a) = &g.accent {
        for p in a.patterns.iter().take(30) {
            let places: String = p
                .places
                .split('\t')
                .filter_map(|x| x.parse().ok())
                .map(place_letter)
                .collect();
            println!("accent {:4} {:6} {places}", p.name, p.words);
        }
    }
    // Irregular forms: how many differ only in stress.
    let bare = flexion::Grammar {
        irregular: flexion::Irregular::default(),
        ..g.clone()
    };
    let only_stress = learned
        .irregular
        .iter()
        .filter(|(w, c, f)| {
            let built = bare.candidates(w, *c, &flexion::Known::default());
            built.first().is_some_and(|b| {
                g.orthography.read(&b.form).letters == g.orthography.read(f).letters
            })
        })
        .count();
    println!(
        "irregular forms {}, of them only stress differs {only_stress}",
        learned.irregular.len()
    );
    for (w, c, f) in learned
        .irregular
        .iter()
        .step_by(learned.irregular.len().max(1) / 40 + 1)
        .take(40)
    {
        let built = bare.best(w, *c, &flexion::Known::default());
        println!("  {w} cell {c}: listed {f}, grammar {built}");
    }
    Ok(())
}

/// The workspace `--workspace` names, for a run that writes into another
/// checkout than the one it was built from.
static WORKSPACE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// `--workspace`'s directory as an absolute, canonical path, resolved once
/// before any worker is scheduled (a worker started in another directory
/// then writes where its parent does).
fn given_workspace(dir: &str) -> Result<PathBuf, String> {
    let real = std::path::Path::new(dir)
        .canonicalize()
        .map_err(|e| format!("--workspace {dir}: {e}"))?;
    if !is_workspace(&real)? {
        return Err(format!("--workspace {dir}: no cargo workspace there"));
    }
    Ok(real)
}

/// The workspace this run writes into (crates, READMEs, the build cache):
/// `--workspace`'s, or else the one the current directory is in, which must
/// be the one this binary was built from.
fn workspace() -> Result<PathBuf, String> {
    if let Some(given) = WORKSPACE.get() {
        return Ok(given.clone());
    }
    let here = std::env::current_dir().map_err(|e| format!("the current directory: {e}"))?;
    found_workspace(&here, &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."))
}

/// The workspace `start` is in (the nearest directory up from it whose
/// `Cargo.toml` has a `[workspace]`), if it is `built_from`.
fn found_workspace(
    start: &std::path::Path,
    built_from: &std::path::Path,
) -> Result<PathBuf, String> {
    let mut found = None;
    for dir in start.ancestors() {
        if is_workspace(dir)? {
            found = Some(dir);
            break;
        }
    }
    let real = |dir: &std::path::Path| dir.canonicalize().ok();
    let same = |dir: &std::path::Path| real(dir).is_some() && real(dir) == real(built_from);
    match found {
        Some(dir) if same(dir) => Ok(dir.to_path_buf()),
        Some(dir) => Err(format!(
            "this xtask was built from {}, not {}: run it there, or pass --workspace {}",
            (built_from.canonicalize())
                .unwrap_or_else(|_| built_from.to_path_buf())
                .display(),
            dir.display(),
            dir.display()
        )),
        None => Err(format!(
            "{} is in no cargo workspace: run it in one, or pass --workspace <dir>",
            start.display()
        )),
    }
}

/// Whether `dir`'s `Cargo.toml` makes it a workspace: a `[workspace]`
/// header line (spaces and a comment allowed). No `Cargo.toml` is no
/// workspace; one that cannot be read is an error naming it.
fn is_workspace(dir: &std::path::Path) -> Result<bool, String> {
    let path = dir.join("Cargo.toml");
    let toml = match std::fs::read_to_string(&path) {
        Ok(toml) => toml,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    Ok(toml.lines().any(|l| {
        let line = l.split('#').next().unwrap_or("").trim();
        line.strip_prefix('[')
            .and_then(|l| l.strip_suffix(']'))
            .is_some_and(|name| name.trim() == "workspace")
    }))
}

/// Rewrite a built crate's README with the current intro and text, its
/// report from the facts it keeps (see `flexion_train::bundle::FACTS`).
fn readme(lang: &Language) -> Result<(), String> {
    let path = workspace()?
        .join("languages")
        .join(lang.name)
        .join("README.md");
    let facts = path.with_file_name(flexion_train::bundle::FACTS);
    let facts = std::fs::read_to_string(&facts).map_err(|e| format!("{}: {e}", facts.display()))?;
    let (report, _) = flexion_train::report::report(&flexion_train::bundle::read_facts(&facts)?);
    // The grammar files its parts of speech have.
    let src = path.with_file_name("src");
    let mut files: Vec<String> = std::fs::read_dir(&src)
        .map_err(|e| format!("{}: {e}", src.display()))?
        .flatten()
        .filter_map(|part| std::fs::read_dir(part.path()).ok())
        .flatten()
        .flatten()
        .filter_map(|f| f.file_name().into_string().ok())
        .collect();
    if src.join("marks.rs").exists() {
        files.push("marks.rs".to_string());
    }
    files.sort();
    files.dedup();
    let text = flexion_train::print::readme(lang, &report, &files);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Where builds keep what they learned (see `flexion_train::saved`), and
/// their logs and formatting.
fn build_cache() -> Result<PathBuf, String> {
    Ok(workspace()?.join("target").join("build-cache"))
}

/// Load or compute a full, calibrated build, with its facts by query over
/// its bundle. Unmeasured grammars never use this cache.
fn measured_build<'s>(
    lang: &Language,
    script: &'s script::Script,
    settings: choose::Settings,
    relearn: bool,
) -> Result<(Vec<learn::Learned<'s>>, Vec<flexion_train::bundle::Facts>), String> {
    lang.validate()?;
    let saved = build_cache()?;
    // The sealed list is part of what a build learns from (without it): it
    // must be there for a kept build too, and its pin is in the key.
    let sealed = sealed_list(lang)?;
    let key = build_key(lang, settings, &cache(lang), sealed.as_ref())?;
    let kept = if relearn {
        None
    } else {
        flexion_train::saved::load(&saved, lang.name, key, script).unwrap_or_else(|e| {
            eprintln!("{e}: learning afresh");
            None
        })
    };
    let (grammars, bundle) = match kept {
        Some(kept) => {
            eprintln!(
                "{}: learned and measured before (key {key:016x})",
                lang.name
            );
            kept
        }
        None => {
            let (data, _) = split_at(lang, &cache(lang), sealed.as_ref())?;
            let (grammars, bundle) = flexion_train::pipeline::build(lang, script, &data, settings)?;
            match flexion_train::saved::save(&saved, lang.name, key, script, &grammars, &bundle) {
                Ok(()) => eprintln!("{}: saved (key {key:016x})", lang.name),
                Err(e) => eprintln!("{}: not saved: {e}", lang.name),
            }
            (grammars, bundle)
        }
    };
    Ok((grammars, flexion_train::bundle::facts(bundle.as_slice())?))
}

/// The key a build of `lang` from the extract at `extract`, without what
/// `sealed` seals, is kept under: its pin's whole line in it (see
/// [`flexion_train::saved::key`]).
fn build_key(
    lang: &Language,
    settings: choose::Settings,
    extract: &std::path::Path,
    sealed: Option<&flexion_train::families::Sealed>,
) -> Result<u64, String> {
    let pin = sealed.map(|s| s.pin.as_str());
    flexion_train::saved::key(lang, &config_source(), settings, extract, pin)
}

/// `cargo xtask build <language>`: learn the language's grammar and measure
/// it, unless that is saved under its key, and write its crate: only the
/// files whose bytes changed.
fn build(lang: &Language, relearn: bool, ship_only: bool) -> Result<(), String> {
    let t = Instant::now();
    let script = script::Script::new(&lang.spelling);
    let settings = choose::Settings::default();
    let (grammars, mut facts) = if ship_only {
        let grammars = flexion_train::pipeline::ship(lang, &script, &load(lang)?, settings)?;
        (grammars, Vec::new())
    } else {
        measured_build(lang, &script, settings, relearn)?
    };
    let parts: Vec<flexion_train::print::Part<'_, '_>> = lang
        .parts
        .iter()
        .zip(&grammars)
        .map(|(spec, learned)| flexion_train::print::Part { spec, learned })
        .collect();
    let mut files = flexion_train::print::files(lang, &script, &parts, "")?;
    if ship_only {
        files.retain(|(p, _)| p.starts_with("src/"));
    } else {
        // The code's size, per part of speech, goes into the report too.
        for (f, part) in facts.iter_mut().zip(&lang.parts) {
            let dir = format!("src/{}/", part.name);
            let mine = files.iter().filter(|(p, _)| p.starts_with(&dir));
            f.sizes = mine.fold((0, 0), |(l, b), (_, t)| {
                (l + t.lines().count(), b + t.len())
            });
        }
        let (report, _) = flexion_train::report::report(&facts);
        let readme = flexion_train::print::readme(
            lang,
            &report,
            &flexion_train::print::grammar_names(&files),
        );
        if let Some(file) = files.iter_mut().find(|(path, _)| path == "README.md") {
            file.1 = readme;
        }
        let kept = flexion_train::bundle::facts_text(&facts)?;
        files.push((flexion_train::bundle::FACTS.to_string(), kept));
    }
    // Formatted apart, then written into the crate where its bytes differ.
    let stage = build_cache()?.join("stage").join(lang.name);
    flexion_train::print::write(&stage, &files)?;
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(stage.join("src/lib.rs"))
        .status()
        .map_err(|e| format!("rustfmt: {e}"))?;
    if !status.success() {
        return Err("rustfmt failed on the written crate".into());
    }
    let formatted = files
        .iter()
        .map(|(path, _)| {
            let at = stage.join(path);
            let text =
                std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
            Ok((path.clone(), text))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let dir = workspace()?.join("languages").join(lang.name);
    let written = flexion_train::print::write(&dir, &formatted)?;
    eprintln!(
        "wrote {} ({written} of {} files changed) in {:.0}s",
        dir.display(),
        formatted.len(),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}

/// `cargo xtask build all` (or `build a,b`): each language built in a
/// process of its own, `lanes` at once (see [`lanes::run`]), its output in
/// `target/build-cache/logs/<language>.log`.
fn build_all(
    langs: &[Language],
    relearn: bool,
    ship_only: bool,
    lanes: usize,
    wrap: Option<&str>,
) -> Result<(), String> {
    let sealed = SEALED.get().map(String::as_str);
    let jobs = build_jobs(langs, relearn, ship_only, &workspace()?, sealed)?;
    lanes::run(jobs, lanes::Kind::Build, lanes, wrap, |_, _| {})
}

/// A `build` of each language as a worker (`--worker`: it leaves the root
/// README to the build that started it) writing into `workspace`, its
/// output in the workspace's `target/build-cache/logs/`.
fn build_jobs(
    langs: &[Language],
    relearn: bool,
    ship_only: bool,
    workspace: &std::path::Path,
    sealed: Option<&str>,
) -> Result<Vec<lanes::Job>, String> {
    let logs = workspace.join("target").join("build-cache").join("logs");
    let at = workspace
        .to_str()
        .ok_or_else(|| format!("{}: not UTF-8", workspace.display()))?;
    Ok(langs
        .iter()
        .map(|l| lanes::Job {
            lang: l.name,
            args: ["build", l.name, "--worker", "--workspace"]
                .into_iter()
                .map(str::to_string)
                .chain([at.to_string()])
                .chain(relearn.then(|| "--relearn".to_string()))
                .chain(ship_only.then(|| "--ship-only".to_string()))
                .chain(sealed_args(sealed))
                .collect(),
            log: logs.join(format!("{}.log", l.name)),
        })
        .collect())
}

/// One letter per accent place, for patterns printed in a row.
fn place_letter(p: flexion::Place) -> char {
    match p {
        flexion::Place::Stem => 's',
        flexion::Place::Ending => 'E',
        flexion::Place::Recessive => 'r',
        flexion::Place::Last => 'L',
        flexion::Place::NextToLast => 'N',
    }
}

#[cfg(test)]
mod tests {
    use super::{Flags, sig23_flags, sweep_languages};

    #[test]
    fn sweep_languages_validates_against_shipped_set() {
        let all = sweep_languages(None).ok().unwrap_or_default();
        assert!(all.contains(&"german") && !all.contains(&"ukrainian"));
        // Preserves shipped order and deduplicates repeated names.
        assert_eq!(
            sweep_languages(Some("french,german,french")),
            Ok(vec!["german", "french"])
        );
        // Rejects unshipped and unknown names, alone or mixed with shipped ones.
        for bad in ["ukrainian", "german,ukrainian", "bogus", ""] {
            assert!(sweep_languages(Some(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn sig23_model_switches_are_for_one_language_only() {
        for flag in ["--generic", "--ranked"] {
            let parsed = Flags::parse(&[flag.to_string()]).unwrap();
            assert!(parsed.validate_for("sig23").is_ok());
            assert!(sig23_flags("deu", &parsed).is_ok());
            let err = sig23_flags("all", &parsed).unwrap_err();
            assert!(
                err.contains(&format!("{flag} is for one language")),
                "{err}"
            );
        }
    }

    #[test]
    fn flags_are_known_and_each_takes_its_value() {
        let parse = |s: &str| {
            let args: Vec<String> = s.split_whitespace().map(String::from).collect();
            Flags::parse(&args)
        };
        let f = parse("file.tsv --pos noun --quick --fold 3");
        assert_eq!(
            f.as_ref().map(|f| f.rest.clone()),
            Ok(vec!["file.tsv".to_string()])
        );
        let pos = f.as_ref().ok().and_then(|f| f.values.get("--pos"));
        assert_eq!(pos.map(String::as_str), Some("noun"));
        assert!(f.as_ref().is_ok_and(|f| f.switches.contains("--quick")));
        // A flag never swallows the next one, a typo or short flag isn't ignored,
        // and a value isn't given twice.
        for (bad, needle) in [
            ("--pos --quick", "--pos needs a value"),
            ("--to -h", "--to needs a value"),
            ("--to -p", "--to needs a value"),
            ("--qucik", "unknown flag --qucik"),
            ("-p english", "unknown flag -p"),
            ("-h", "unknown flag -h"),
            ("--pos", "--pos needs a value"),
            ("--fold 1 --fold 2", "--fold given twice"),
        ] {
            let err = parse(bad).expect_err(bad);
            assert!(err.contains(needle), "{bad}: {err}");
        }
        assert_eq!(
            parse("--min-gain -0.5")
                .ok()
                .and_then(|f| f.values.get("--min-gain").cloned())
                .as_deref(),
            Some("-0.5")
        );
        assert_eq!(
            parse("--apart -")
                .ok()
                .and_then(|f| f.values.get("--apart").cloned())
                .as_deref(),
            Some("-")
        );
        assert_eq!(
            parse("--word=-ebilmek")
                .ok()
                .and_then(|f| f.values.get("--word").cloned())
                .as_deref(),
            Some("-ebilmek")
        );
        assert!(
            parse("--word=")
                .expect_err("empty inline")
                .contains("--word needs a value")
        );
        assert!(
            Flags::parse(&["--word".into(), String::new()])
                .expect_err("empty value")
                .contains("--word needs a value")
        );
        assert_eq!(
            parse("-- -baseline.tsv").map(|f| f.rest),
            Ok(vec!["-baseline.tsv".to_string()])
        );
        let worker_args = super::sweep_worker_args(
            &super::Sweep {
                dir: super::PathBuf::from("-results"),
                last: false,
                diagnose: false,
                pool: false,
            },
            "english",
            Some("-lists"),
        );
        assert_eq!(worker_args[0], "sweep");
        assert_eq!(worker_args[1], "./-results");
        assert!(!worker_args[1].starts_with('-'));
        let child = Flags::parse(&worker_args[2..])
            .and_then(|f| f.validate_for("sweep").map(|()| f))
            .unwrap();
        assert_eq!(
            child.values.get("--one").map(String::as_str),
            Some("english")
        );
        assert_eq!(
            child.values.get("--sealed").map(String::as_str),
            Some("-lists")
        );
        assert!(
            parse("--word=-ebilmek --word foo")
                .expect_err("dup word")
                .contains("--word given twice")
        );
        // Inapplicable flags, incompatible modes, and wrong positional counts
        // are rejected per command with specific diagnostics.
        for (args, cmd, needle) in [
            ("--dev foo.dev", "try", "--dev is not valid for `try`"),
            ("--pos noun", "build", "--pos is not valid for `build`"),
            ("--fold 3", "sig23", "--fold is not valid for `sig23`"),
            (
                "--fold 3",
                "inspect",
                "inspect: --fold and --final require --holdout",
            ),
            (
                "--final",
                "inspect",
                "inspect: --fold and --final require --holdout",
            ),
            ("--parts", "inspect", "inspect: --parts requires --word"),
            (
                "--final --fold 2",
                "try",
                "try: --final scores tenth 0, not another --fold",
            ),
            (
                "--fold 2 --final",
                "audit",
                "audit: --final scores tenth 0, not another --fold",
            ),
            (
                "--holdout --final --fold 2",
                "inspect",
                "inspect: --final scores tenth 0, not another --fold",
            ),
            (
                "--one italian --only turkish",
                "sweep",
                "sweep: --only cannot be combined with --one",
            ),
            (
                "--one italian --lanes 2",
                "sweep",
                "sweep: --lanes cannot be combined with --one",
            ),
            ("b extra", "compare", "compare: unexpected argument extra"),
            ("", "compare", "compare: missing argument"),
            ("", "nonce", "nonce: missing argument"),
        ] {
            let err = parse(args).unwrap().validate_for(cmd).expect_err(args);
            assert!(err.contains(needle), "{cmd} {args}: {err}");
        }
        assert!(
            parse("--word bello --parts")
                .unwrap()
                .validate_for("inspect")
                .is_ok()
        );
        assert!(
            parse("--holdout --fold 3")
                .unwrap()
                .validate_for("inspect")
                .is_ok()
        );
        assert!(parse("b").unwrap().validate_for("compare").is_ok());
        assert!(parse("file.tsv").unwrap().validate_for("nonce").is_ok());
        assert!(
            parse("--train a --dev b --diagnose")
                .unwrap()
                .validate_for("sig23")
                .is_ok()
        );
        assert!(
            parse("--pos noun --quick --fold 3")
                .unwrap()
                .validate_for("try")
                .is_ok()
        );
        // Switch with `=value` is rejected as unknown flag; repeated switches stay set.
        assert!(
            parse("--final=1")
                .expect_err("switch with value")
                .contains("unknown flag --final=1")
        );
        // The editors' sidecar is gone: an extract carries their analyses.
        assert!(
            parse("--editors")
                .expect_err("no sidecar")
                .contains("unknown flag --editors")
        );
        let repeated = parse("--quick --quick").unwrap();
        assert!(repeated.validate_for("try").is_ok());
        assert!(repeated.switches.contains("--quick"));
        // Every known flag accepts its documented commands (catches typos in `flag_spec`).
        for (cmd, sample) in [
            ("extract", "--to out.json --examples --custodian"),
            ("build", "--relearn --ship-only --lanes 2 --wrap echo"),
            ("readme", ""),
            ("nonce", "file.tsv"),
            ("compare", "other.tsv --apart noun"),
            (
                "sweep",
                "--final --diagnose --pool --only english --lanes 2 --wrap echo",
            ),
            ("sweep", "--one english"),
            (
                "sig23",
                "--train a --dev b --out c --wiktionary --combine --diagnose",
            ),
            (
                "try",
                "--pos noun --errors 5 --quick --fold 0 --final --given --save a --hold-cells auto --train-share 50 --drop-cells 10 --pool --diagnose --without-editions --min-gain 2 --rule-bits 3 --letter-bits 4 --smoothing 0.5",
            ),
            ("audit", "--pos noun --cells 0 --n 10 --fold 0 --final"),
            ("bench", "--pos noun --dump a.jsonl"),
            (
                "inspect",
                "--pos noun --word cat --parts --holdout --fold 0 --final",
            ),
        ] {
            let parsed = parse(sample).unwrap_or_else(|e| panic!("{cmd}: {e}"));
            assert!(parsed.validate_for(cmd).is_ok(), "{cmd}: {sample}");
        }
        let defaults = super::TryOptions::default();
        assert_eq!((defaults.share, defaults.test), (100, super::eval::DEVELOP));
    }

    #[test]
    fn a_non_final_try_never_looks_at_the_test_tenth() {
        // Turkish adjectives learn from nouns and are few (each tenth of
        // them left out in turn): changing only tenth-0 forms changes no
        // outcome, changing a training tenth's does.
        let lang = flexion_configs::turkish::language();
        let letters: Vec<char> = "abcdefghijklmnoprstuvyz".chars().collect();
        let word = |part: &str, i: usize, changed: Option<u64>| {
            let p = lang.parts.iter().find(|p| p.name == part).unwrap();
            let shape = flexion_train::shape(&lang, p).unwrap();
            let n = letters.len();
            let key = format!("{part}{}{}", letters[i / n % n], letters[i % n]);
            let suffix = if Some(super::eval::bucket(&key)) == changed {
                "lar"
            } else {
                "ler"
            };
            let lemma = shape.lemma_cell.unwrap_or(0);
            let other = (0..shape.cells).find(|&c| c != lemma).unwrap();
            let mut cells = vec![Vec::new(); shape.cells];
            cells[lemma] = vec![key.clone()];
            cells[other] = vec![format!("{key}{suffix}")];
            super::Lexeme {
                cells,
                lemma: key.clone(),
                full: key.clone(),
                key,
                inherent: vec![0; shape.inherent.len()],
                order: i,
                senses: 1,
                source: 0,
                vulgar: false,
                of: super::extract::Of::Own,
                editors: Default::default(),
                links: Vec::new(),
            }
        };
        let data = |changed: Option<u64>| -> Vec<super::PosData> {
            (lang.parts.iter())
                .map(|p| super::PosData {
                    lexemes: match p.name {
                        "noun" => (0..300).map(|i| word("noun", i, changed)).collect(),
                        "adjective" => (0..60).map(|i| word("adjective", i, changed)).collect(),
                        _ => Vec::new(),
                    },
                    ..Default::default()
                })
                .collect()
        };
        let run = |changed: Option<u64>| {
            let o = super::TryOptions {
                quick: true,
                ..super::TryOptions::default()
            };
            let mut saved = Vec::new();
            let mut marks = super::Marks::new();
            for part in ["noun", "adjective"] {
                let data = data(changed);
                let corpus = super::Corpus::new(&lang, &data).unwrap();
                let views = super::scope(&corpus, &o).unwrap();
                super::try_tenth(
                    &lang,
                    (&corpus, &views),
                    Some(part),
                    &o,
                    true,
                    &mut saved,
                    &mut marks,
                )
                .unwrap();
            }
            saved
        };
        let unchanged = run(None);
        assert_eq!(run(Some(super::eval::TEST)), unchanged);
        let answers = |gz: &[u8]| {
            super::bundle::lines(gz)
                .filter_map(|line| match line.unwrap() {
                    super::bundle::Line::Form { outcome, .. } => Some((outcome.rank, outcome.top)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_ne!(answers(&run(Some(5))), answers(&unchanged));
        check_comparison_contract(&unchanged);
    }

    // Exercise real gzip members, including the small part's own-word roster.
    fn check_comparison_contract(saved: &[u8]) {
        use super::bundle::{self, Line};
        let dir = scratch("compare");
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::write(&a, saved).unwrap();
        let check = |change: &dyn Fn(&mut Vec<Line>)| {
            let mut lines = bundle::lines(saved).collect::<Result<Vec<_>, _>>().unwrap();
            change(&mut lines);
            let mut w = bundle::Writer::new(Vec::new());
            for line in lines {
                w.line(&line).unwrap();
            }
            std::fs::write(&b, w.finish().unwrap()).unwrap();
            super::outcomes::compare(&a, &b, None, true)
        };
        check(&|_| {}).unwrap();
        // Repeated headers/rosters, a different realized mask, and a changed
        // subgroup must not pass just because the scored cells still match.
        assert!(check(&|lines| lines.insert(0, lines[0].clone())).is_err());
        assert!(
            check(&|lines| {
                let i = lines
                    .iter()
                    .position(|l| matches!(l, Line::Entries { .. }))
                    .unwrap();
                lines.insert(i, lines[i].clone());
            })
            .is_err()
        );
        assert!(
            check(&|lines| {
                for line in lines {
                    if let Line::Part {
                        inputs: Some(inputs),
                        ..
                    } = line
                    {
                        inputs.masked.push(0);
                    }
                }
            })
            .is_err()
        );
        assert!(
            check(&|lines| {
                for line in lines {
                    if let Line::Entries { entries, .. } = line {
                        for entry in entries {
                            entry.on = !entry.on;
                        }
                    }
                }
            })
            .is_err()
        );
        let form = |lines: &[Line]| {
            lines
                .iter()
                .position(|l| matches!(l, Line::Form { .. }))
                .unwrap()
        };
        assert!(
            check(&|lines| {
                lines.remove(form(lines));
            })
            .is_err()
        );
        super::outcomes::compare(&a, &b, None, false).unwrap();
        assert!(
            check(&|lines| {
                let i = form(lines);
                lines.insert(i, lines[i].clone());
            })
            .is_err()
        );
        assert!(
            check(&|lines| {
                let i = form(lines);
                if let Line::Form { gold, .. } = &mut lines[i] {
                    *gold = Some("different".into());
                }
            })
            .is_err()
        );
        assert!(
            check(&|lines| {
                for line in lines {
                    if let Line::Part { cells, .. } = line {
                        cells[0].push_str(" renamed");
                    }
                }
            })
            .is_err()
        );
        std::fs::write(dir.join("languages.txt"), "turkish\nlatin\n").unwrap();
        std::fs::write(
            dir.join("summary.tsv"),
            "language\tseconds\tpeak MB\nturkish\t2\t5\n",
        )
        .unwrap();
        std::fs::write(dir.join("turkish.jsonl.gz"), saved).unwrap();
        assert!(
            super::outcomes::compare(&dir, &dir, None, true)
                .unwrap_err()
                .contains("incomplete sweep")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_train_share_samples_the_words_learned_from_too() {
        // Turkish adjectives learn from nouns: `--train-share 50` keeps half
        // of those as of the adjectives, by the same hash.
        let lang = flexion_configs::turkish::language();
        let noun = |key: String| super::Lexeme {
            cells: vec![vec![key.clone()]],
            lemma: key.clone(),
            full: key.clone(),
            key,
            inherent: Vec::new(),
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of: super::extract::Of::Own,
            editors: Default::default(),
            links: Vec::new(),
        };
        let data: Vec<_> = (lang.parts.iter())
            .map(|p| super::PosData {
                lexemes: match p.name {
                    "noun" => (0..200).map(|i| noun(format!("ev{i}"))).collect(),
                    _ => Vec::new(),
                },
                ..Default::default()
            })
            .collect();
        let corpus = super::Corpus::new(&lang, &data).unwrap();
        let adjective = lang.parts.iter().find(|p| p.name == "adjective").unwrap();
        let o = super::TryOptions {
            share: 50,
            ..super::TryOptions::default()
        };
        // What `try` learns from: its own words, its host words, its marks.
        let every = corpus.split(o.test).unwrap().train().part(&lang, adjective);
        let half = super::scope(&corpus, &o)
            .unwrap()
            .train()
            .part(&lang, adjective);
        let expected: Vec<_> = (every.iter().copied())
            .filter(|l| super::measure::kept(&l.key, 50))
            .collect();
        assert!(!expected.is_empty() && expected.len() < every.len());
        let keys =
            |ls: Vec<&super::Lexeme>| ls.into_iter().map(|l| l.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(half), keys(expected));
    }

    #[test]
    fn try_pools_a_part_by_what_its_own_scope_sees() {
        // 49,999 nouns a non-final run sees, and one of the READMEs' tenth
        // it doesn't: the part pools on tenth 2, not on the final run.
        let lang = flexion_configs::turkish::language();
        let mut keys = (0..).map(|i| format!("ev{i}"));
        let mut nouns: Vec<String> = (keys.by_ref())
            .filter(|k| super::eval::bucket(k) != super::eval::TEST)
            .take(super::POOLED - 1)
            .collect();
        nouns.extend(keys.find(|k| super::eval::bucket(k) == super::eval::TEST));
        let i = lang.parts.iter().position(|p| p.name == "noun").unwrap();
        let data: Vec<_> = (0..lang.parts.len())
            .map(|p| super::PosData {
                lexemes: (nouns.iter().filter(|_| p == i))
                    .map(|k| super::Lexeme {
                        cells: vec![vec![k.clone()]],
                        lemma: k.clone(),
                        full: k.clone(),
                        key: k.clone(),
                        inherent: Vec::new(),
                        order: 0,
                        senses: 1,
                        source: 0,
                        vulgar: false,
                        of: super::extract::Of::Own,
                        editors: Default::default(),
                        links: Vec::new(),
                    })
                    .collect(),
                ..Default::default()
            })
            .collect();
        let corpus = super::Corpus::new(&lang, &data).unwrap();
        let pools = |test| {
            let o = super::TryOptions {
                test,
                ..super::TryOptions::default()
            };
            super::pools(&super::scope(&corpus, &o).unwrap(), i)
        };
        assert!(pools(2) && !pools(super::eval::TEST));
    }

    #[test]
    fn build_workers_leave_the_root_readme_to_their_parent() {
        let langs = [flexion_configs::french::language()];
        let jobs = super::build_jobs(
            &langs,
            true,
            false,
            std::path::Path::new("/w"),
            Some("-lists"),
        )
        .unwrap();
        let args = jobs.first().map(|j| j.args.clone()).unwrap_or_default();
        assert_eq!(args.get(..2), Some(&["build".into(), "french".into()][..]));
        let flags = Flags::parse(args.get(2..).unwrap_or_default()).unwrap();
        assert!(flags.validate_for("build").is_ok());
        assert!(flags.switches.contains("--worker") && flags.switches.contains("--relearn"));
        assert!(!super::writes_root_readme(&flags));
        // Any build not started as a worker writes it.
        for asked in [
            &[][..],
            &["--relearn".to_string(), "--lanes".into(), "2".into()],
        ] {
            assert!(super::writes_root_readme(&Flags::parse(asked).unwrap()));
        }
        // And write where their parent does.
        let at = flags.values.get("--workspace").map(String::as_str);
        assert_eq!(at, Some("/w"));
        // And learn without the lists their parent was given.
        let lists = flags.values.get("--sealed").map(String::as_str);
        assert_eq!(lists, Some("-lists"));
    }

    /// A scratch directory of the test's own.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An extract of `lang`'s of the nouns `words` and a link-only page,
    /// written in `dir` as `extract` writes one.
    fn extract_of(
        lang: &super::Language,
        words: &[&str],
        dir: &std::path::Path,
    ) -> (super::extract::Header, std::path::PathBuf) {
        let header = super::extract::Header {
            made_by: super::extract::made_by(lang, &super::config_source()).unwrap(),
            dumps: vec![("Dump.jsonl".into(), 3, "0123456789abcdef".into())],
        };
        let noun = |k: &&str| -> super::Lexeme {
            serde_json::from_value(serde_json::json!({
                "lemma": k, "full": k, "key": k, "cells": [[k]], "inherent": [], "order": 0,
            }))
            .unwrap()
        };
        let mut data = vec![super::PosData::default(); lang.parts.len()];
        data[0].lexemes = words.iter().map(noun).collect();
        let page = |key: &str, link: &str| super::extract::Page {
            key: key.into(),
            links: vec![link.into()],
        };
        data[0].pages = vec![page("evv", "ev"), page("gözz", "göz")];
        let path = dir.join(format!("{}.json", lang.name));
        super::extract::write(&path, header.clone(), &data).unwrap();
        (header, path)
    }

    #[test]
    fn a_build_is_kept_under_its_list_s_whole_pin() {
        use flexion_train::families;
        let dir = scratch("key");
        let turkish = flexion_configs::by_name("turkish").unwrap();
        let (header, path) = extract_of(&turkish, &["kedi", "ev"], &dir);
        let list = families::list(&["ev".to_string()]);
        std::fs::write(dir.join("turkish.txt"), &list).unwrap();
        let pins = families::pin_line("turkish", &list, &header);
        let sealed = super::sealed::of("turkish", &pins, &dir).unwrap();
        // The same list pinned to another extract: kept under another key.
        let other = format!("{} 0123456789abcdef turkish.txt", families::digest(&list));
        let repinned = super::sealed::of("turkish", &other, &dir).unwrap();
        let settings = super::choose::Settings::default();
        let key =
            |s: Option<&families::Sealed>| super::build_key(&turkish, settings, &path, s).unwrap();
        assert_ne!(key(sealed.as_ref()), key(repinned.as_ref()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_shipped_language_has_a_pin() {
        for lang in flexion_configs::all() {
            let pin = flexion_train::families::pin(super::sealed::PINS, lang.name);
            assert!(matches!(pin, Ok(Some(_))), "{}", lang.name);
        }
    }

    #[test]
    fn a_shipped_language_s_examples_need_its_custodian() {
        for lang in flexion_configs::all() {
            assert!(super::sealed::examples(lang.name, super::sealed::PINS, false).is_err());
            assert!(super::sealed::examples(lang.name, super::sealed::PINS, true).is_ok());
        }
        assert!(super::sealed::examples("czech", super::sealed::PINS, false).is_ok());
        // The command itself refuses, before it reads a dump, for a
        // language not shipped that has a pin too.
        let dir = scratch("custodian");
        let to = dir.join("out.json").display().to_string();
        let args = ["--examples", "--to", to.as_str()].map(String::from);
        let flags = super::Flags::parse(&args).unwrap();
        let czech = flexion_configs::by_name("czech").unwrap();
        let pins = "0123456789abcdef 0123456789abcdef czech.txt";
        let e = super::extract_command(&czech, &flags, pins).unwrap_err();
        assert!(e.contains("--custodian"), "{e}");
        assert!(!dir.join("out.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn loading_gives_only_the_kept_entries() {
        use flexion_train::families;
        let dir = scratch("loading");
        let keys = |d: &[super::PosData]| -> Vec<String> {
            (d.iter().flat_map(|d| &d.lexemes))
                .map(|l| l.key.clone())
                .collect()
        };
        let turkish = flexion_configs::by_name("turkish").unwrap();
        let (header, path) = extract_of(&turkish, &["kedi", "ev", "göz", "el", "kedi"], &dir);
        let list = families::list(&["ev".to_string(), "kedi".to_string()]);
        std::fs::write(dir.join("turkish.txt"), &list).unwrap();
        let pins = families::pin_line("turkish", &list, &header);
        // Through what every command loads with: its pin found, its list
        // read and checked, the extract split.
        let kept = super::load_at(&turkish, &path, &pins, &dir).unwrap();
        assert_eq!(keys(&kept), ["göz", "el"]);
        // The link-only pages that name a sealed key go; the others stay.
        let pages: Vec<&str> = kept
            .iter()
            .flat_map(|d| &d.pages)
            .map(|p| p.key.as_str())
            .collect();
        assert_eq!(pages, ["gözz"]);
        // A language not shipped, without a pin: loaded whole.
        let czech = flexion_configs::by_name("czech").unwrap();
        let (_, path) = extract_of(&czech, &["kedi", "ev", "göz"], &dir);
        let whole = super::load_at(&czech, &path, &pins, &dir).unwrap();
        assert_eq!(keys(&whole), ["kedi", "ev", "göz"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn xtask_writes_only_into_the_checkout_it_was_built_from() {
        let root = std::env::temp_dir().join(format!("xtask-workspace-{}", std::process::id()));
        let (first, second) = (root.join("first"), root.join("second"));
        for dir in [&first, &second] {
            std::fs::create_dir_all(dir.join("xtask/src")).unwrap();
            std::fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
            std::fs::write(dir.join("xtask/Cargo.toml"), "[package]\n").unwrap();
        }
        let found =
            |start: &std::path::Path| super::found_workspace(start, &first.join("xtask/.."));
        // From the checkout it was built from, or a directory in it: there.
        let there = found(&first.join("xtask/src")).map(|w| w.canonicalize().ok());
        assert_eq!(there, Ok(first.canonicalize().ok()));
        // From another checkout, or from none: refused, never the first.
        let elsewhere = found(&second.join("xtask/src")).unwrap_err();
        assert!(elsewhere.contains("--workspace"), "{elsewhere}");
        assert!(found(std::path::Path::new("/")).is_err());
        assert_eq!(super::is_workspace(&second), Ok(true));
        assert_eq!(super::is_workspace(&second.join("xtask")), Ok(false));
        assert_eq!(super::is_workspace(&root), Ok(false));
        // A header with spaces or a comment after it is one too.
        std::fs::write(
            second.join("Cargo.toml"),
            "[workspace]  # all\nmembers = []\n",
        )
        .unwrap();
        assert_eq!(super::is_workspace(&second), Ok(true));
        // A manifest that cannot be read is an error naming it, not "none".
        let unreadable = root.join("unreadable");
        std::fs::create_dir_all(unreadable.join("Cargo.toml")).unwrap();
        let error = super::is_workspace(&unreadable).unwrap_err();
        let manifest = unreadable.join("Cargo.toml").display().to_string();
        assert!(error.contains(&manifest), "{error}");
        assert!(found(&unreadable.join("Cargo.toml")).is_err_and(|e| e == error));
        // `--workspace` given relative or roundabout: one absolute path.
        let given = super::given_workspace(&first.join("xtask/..").to_string_lossy());
        assert_eq!(given, Ok(first.canonicalize().unwrap()));
        let here = std::env::current_dir().unwrap();
        let up = super::given_workspace("..").unwrap();
        assert!(up.is_absolute() && up == here.join("..").canonicalize().unwrap());
        assert!(super::given_workspace(&second.join("xtask").to_string_lossy()).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn every_config_file_is_in_the_extract_header() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/flexion-configs/src");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|f| f.ends_with(".rs"))
            .collect();
        files.sort();
        let mut listed: Vec<String> = super::CONFIGS.iter().map(|(f, _)| f.to_string()).collect();
        listed.sort();
        assert_eq!(files, listed, "a config file the header does not hash");
        // Every file, for every language: a hook may call any of it.
        let source = super::config_source();
        for (file, text) in super::CONFIGS {
            assert!(source.contains(text), "{file}");
        }
    }

    #[test]
    fn cache_path_versions_all_languages_and_tags_case_pair_overrides() {
        let mut tr_lang = flexion_configs::turkish::language();
        let en_lang = flexion_configs::english::language();
        let grc_lang = flexion_configs::ancient_greek::language();
        let tr = super::cache(&tr_lang);
        let en = super::cache(&en_lang);
        let grc = super::cache(&grc_lang);
        assert!(en.ends_with(".cache/flexion/grammar/v2/english.json"));
        assert!(grc.ends_with(".cache/flexion/grammar/v2/ancient-greek.json"));
        assert!(tr.ends_with(".cache/flexion/grammar/v2/turkish-130_69-49_131.json"));
        // Changing a case pair changes the cache's path.
        tr_lang.spelling.case = Some(&[('İ', 'i')]);
        let tr_alt = super::cache(&tr_lang);
        assert!(tr_alt.ends_with(".cache/flexion/grammar/v2/turkish-130_69.json"));
        assert_ne!(tr, tr_alt);
    }
}
