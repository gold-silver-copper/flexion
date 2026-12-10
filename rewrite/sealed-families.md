# The sealed family-disjoint accuracy set

Step 0 of `prompts/rewrite.md` seals a set nobody opens until a cut's final check. This is the
accuracy half: a share of word families per language, held out whole, so no word of a sealed
family can reach training through another form or spelling of it.

The families are built by the trainer itself, from its own extract, in its own key space: the key
every entry is looked up by (`flexion_train::extract::key`: case folded as the language folds it,
Turkish `I` → `ı` and `İ` → `i`; read; its letters keyed, Latin `j` → `i` and macrons off). A first
attempt built them in Python from the dumps with other spelling rules and matched them to the keys
afterwards; Turkish `Irak` and Latin `j`/`i` spellings fell between the two. Nothing is matched
afterwards now: the list holds keys, and loading compares keys.

## Making the lists (the custodian)

```
cargo xtask extract <language>
cargo xtask seal <language> --salt-file <file> [--share 0.05] [--to <dir>]
```

1. **Links.** Extraction records, for each entry, the keys of the words its `form_of` and `alt_of`
   links name, at the top level and in each sense (`Lexeme::links`; the learner's `Entry` doesn't
   carry them). Two kinds are not followed:
   - links in senses tagged `abbreviation`, `acronym`, `initialism`, `clipping`, `contraction`,
     `ellipsis`, `short-form`, `misspelling`, `pronunciation-spelling`, `eye-dialect` or
     `nonstandard`: they name another word or a nonstandard spelling, not a form of the word.
     Followed, they chained 32,724 English words into one family (the first attempt's count).
   - a link from a single word to a phrase: one phrase named by thousands of Finnish possessive
     forms joined 14,591 Finnish words into one family. A phrase's link to a phrase (`gave up` →
     `give up`) is followed.
2. **Families** (`flexion_train::families::families`). Over every part of speech, a union-find on
   keys joins: entries with the same key; an entry with each key its links name; a form-of or
   alt-of page with every entry whose table lists the page's key in a cell other than its lemma's.
   A family is named by its smallest key.
3. **Sealing** (`families::sealed_keys`). A family is sealed when the trainer's hash (`Hashing`,
   FNV-1a with a 64-bit finaliser) of salt, language and family name, as a share of 2^64, is below
   `--share` (default 5%). The salt is read from `--salt-file` (trimmed, not empty), never
   printed or written; a salt file that would be the list is refused.
4. **Output.** `<dir>/<language>.txt`: every key of every sealed family, sorted, one a line,
   written beside it and renamed. `seal` prints only counts (entries, keys, families, families of
   more than one key, the largest, sealed families, keys and entries) and the pin line
   `<list hash> <dumps hash> <language>.txt`, where the dumps hash is of the extract header's
   dumps (name, size, hash each). The pins go in `rewrite/sealed-families.pins`.

## Using them (everyone)

Every command that loads an extract (`build`, `try`, `sweep`, `audit`, `inspect`, `bench`, `nonce`,
`sig23 --wiktionary`) loads it through one function: for a language with a pin, the list (in
`--sealed <dir>`, else `$FLEXION_SEALED`, else `~/.cache/flexion/sealed/families`) is read once,
those bytes are hashed and compared with the pin, the extract header's dumps hash is compared with
the pin's, and the entries whose key is on the list are split off; only the rest is returned. A
missing list, another list, or an extract of other dumps is an error saying how to make a list. A
language with no pin (the unshipped configs) loads whole. The list's hash is in the build-cache
key, and the families and loading code is in the trainer's source the key hashes. `--sealed` is
passed on to `build` and `sweep` workers as one `--sealed=<dir>` argument, and refused by commands
that load no extract.

`cargo xtask extract` prints counts only; words (unmapped tag examples, doubled cells, entries with
another word's table) only with `--examples`. An extract that fails to parse is reported by file,
line and column, never by what it holds.

`cargo xtask sealed <language>` (refused for a language with no pin) learns each part's grammar as
`build` learns the one it scores (`pipeline::scored`: the final split's training words, their marks
model, the sharpness fitted on the dev tenth), from the kept entries, asks it every form of each
sealed entry from the headword, and prints and writes (`--out-dir`, default `target/sealed`) totals
only: sealed words, forms, top-1 right, and the floor's letters right on the same forms.

## Accepted, not covered

- A word typed to `inspect --word`, or a `nonce` file's rows, are the user's own input: they are
  not checked against the list.
- A kept entry of its own whose table happens to list a string that is also a sealed entry's key,
  with no link and no form-of page joining them (a homograph), stays, table and all.
- A form-of page without a table of its own is no entry, so its links are not recorded: it cannot
  be trained on, but it does not join the words it names either.

## Rules for the sealed lists

The lists stay on the machine that made them. Nobody reads them, tunes on them or prints words from
them until a cut's final check. A cut uses a list only to keep its entries out of training and to
score on them at that final check. Rerunning `seal` with the same extract and salt gives the same
list and the same pin.
