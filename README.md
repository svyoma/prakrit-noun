# prakrit-noun

A command-line declension generator for Prakrit nouns, written in Rust. Give it
a stem and a gender and it prints the singular and plural forms of all seven
cases.

## Install

You need a recent stable Rust toolchain from [rustup.rs](https://rustup.rs/).

```sh
git clone https://github.com/svyoma/prakrit-noun.git
cd prakrit-noun
cargo install --path .
```

Or build without installing with `cargo build --release`; the binary is written
to `target/release/`.

## Usage

```
prakrit-noun [OPTIONS] [STEMS]...

  -g, --gender <m|f|n>        gender of the stems (default: m)
  -s, --script <both|deva|hk> script of the forms in the table (default: both)
      --json                  print JSON
  -h, --help
  -V, --version
```

Stems may be written in Devanagari or
[Harvard-Kyoto](https://en.wikipedia.org/wiki/Harvard-Kyoto).

```console
$ prakrit-noun deva
deva (masculine)
First Case
  sg: देवो (devo)
  pl: देवा (devA)
Second Case
  sg: देवं (devaM)
  pl: देवा (devA), देवे (deve)
Third Case
  sg: देवेण (deveNa), देवेणं (deveNaM)
  pl: देवेहि (devehi), देवेहिं (devehiM), देवेहिँ (devehi~)
Fourth Case
  sg: देवस्स (devassa)
  pl: देवाण (devANa), देवाणं (devANaM)
Fifth Case
  sg: देवत्तो (devatto), देवाओ (devAo), देवाउ (devAu), देवाहि (devAhi), देवाहिन्तो (devAhinto)
  pl: देवत्तो (devatto), देवाओ (devAo), देवाउ (devAu), देवाहि (devAhi), देवेहि (devehi), देवाहिन्तो (devAhinto), देवेहिन्तो (devehinto), देवासुन्तो (devAsunto), देवेसुन्तो (devesunto)
Sixth Case
  sg: देवस्स (devassa)
  pl: देवाण (devANa), देवाणं (devANaM)
Seventh Case
  sg: देवे (deve), देवम्मि (devammi)
  pl: देवेसु (devesu), देवेसुं (devesuM)
```

```console
$ prakrit-noun --gender f --script hk mAlA
mAlA (feminine)
First Case
  sg: mAlA
  pl: mAlA, mAlAu, mAlAo
Second Case
  sg: mAlaM
  pl: mAlA, mAlAu, mAlAo
Third Case
  sg: mAlAa, mAlAi, mAlAe
  pl: mAlAhi, mAlAhiM, mAlAhi~
Fourth Case
  sg: mAlAa, mAlAi, mAlAe
  pl: mAlANa, mAlANaM
Fifth Case
  sg: mAlatto, mAlAa, mAlAi, mAlAe, mAlAo, mAlAu, mAlAhinto
  pl: mAlatto, mAlAo, mAlAu, mAlAhinto, mAlAsunto
Sixth Case
  sg: mAlAa, mAlAi, mAlAe
  pl: mAlANa, mAlANaM
Seventh Case
  sg: mAlAa, mAlAi, mAlAe
  pl: mAlAsu, mAlAsuM
```

### Batch input and JSON

With no stems on the command line, stems are read from standard input, one per
line:

```sh
prakrit-noun --gender n --json < stems.txt
```

`--json` prints an array with one object per stem. Each has `input`, `gender`
and either `cases` (every case with `hk` and `devanagari` forms, each split
into `sg` and `pl`) or `error`.

### Rejected stems

Stems containing sounds or conjuncts that Prakrit does not have are reported on
standard error:

```console
$ prakrit-noun bhakta
prakrit-noun: bhakta: The conjunct 'kt' is not allowed in Prakrit.
```

The exit status is 0 if every stem was declined, 1 if any was rejected and 2
for usage or input/output errors.

## Coverage

| Gender    | Stem endings with a full table |
|-----------|--------------------------------|
| masculine | a, i, u                        |
| neuter    | a, i, u                        |
| feminine  | a, A, i, I, u, U               |

For other endings the masculine and neuter tables are mostly empty; an empty
cell is shown as `-`.

## Library

The grammar is also available as a Rust library:

```rust
use prakrit_noun::{decline, Gender};

let table = decline("deva", Gender::Masculine)?;
assert_eq!(table[0].singular, ["devo"]);
```

## Development

```sh
cargo test
cargo clippy --all-targets
```

## Credits

Transliteration between Devanagari and Harvard-Kyoto follows the conventions of
[Aksharamukha](https://github.com/virtualvinodh/aksharamukha) by Vinodh Rajan.

## Licence

[MIT](LICENSE). You are free to use and modify this software, including
commercially, provided the copyright and licence notice is kept in copies or
substantial portions of it.

To credit the author:

> prakrit-noun by Vyom A. Shah, https://github.com/svyoma
