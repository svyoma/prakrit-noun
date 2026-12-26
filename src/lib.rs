//! Prakrit noun declension.
//!
//! ```
//! use prakrit_noun::{decline, Gender};
//!
//! let table = decline("deva", Gender::Masculine).unwrap();
//! assert_eq!(table[0].singular, ["devo"]);
//! ```

pub mod translit;

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

impl Gender {
    pub fn name(self) -> &'static str {
        match self {
            Gender::Masculine => "masculine",
            Gender::Feminine => "feminine",
            Gender::Neuter => "neuter",
        }
    }
}

/// Forms of one case, in Harvard-Kyoto. A list is empty when the rules give no
/// form for that stem ending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub name: &'static str,
    pub singular: Vec<String>,
    pub plural: Vec<String>,
}

/// Why a stem was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Empty,
    Character(&'static str),
    Conjunct(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Empty => f.write_str("Empty input"),
            Error::Character(c) => write!(f, "The character '{c}' is not found in Prakrit."),
            Error::Conjunct(c) => write!(f, "The conjunct '{c}' is not allowed in Prakrit."),
        }
    }
}

impl std::error::Error for Error {}

const NAMES: [&str; 7] = [
    "First Case",
    "Second Case",
    "Third Case",
    "Fourth Case",
    "Fifth Case",
    "Sixth Case",
    "Seventh Case",
];

/// Runs of two or more consonants. An aspirate digraph (`kh`, `dh`, ...)
/// counts as a single consonant.
fn consonant_clusters(hk: &str) -> Vec<&str> {
    const CONSONANTS: &[u8] = b"kgcjTDNtdnpbmyrlvszh";
    const ASPIRABLE: &[u8] = b"kgcjTDtdpb";
    let bytes = hk.as_bytes();
    let mut clusters = Vec::new();
    let (mut i, mut start, mut count) = (0, 0, 0);
    while i < bytes.len() {
        if CONSONANTS.contains(&bytes[i]) {
            if count == 0 {
                start = i;
            }
            let aspirate = ASPIRABLE.contains(&bytes[i]) && bytes.get(i + 1) == Some(&b'h');
            i += if aspirate { 2 } else { 1 };
            count += 1;
            continue;
        }
        if count > 1 {
            clusters.push(&hk[start..i]);
        }
        count = 0;
        i += 1;
    }
    if count > 1 {
        clusters.push(&hk[start..]);
    }
    clusters
}

/// Checks a Harvard-Kyoto stem for sounds and conjuncts Prakrit lacks.
fn validate(hk: &str) -> Result<(), Error> {
    // `R` also catches RR, lR and lRR.
    for c in ["R", "H", "S"] {
        if hk.contains(c) {
            return Err(Error::Character(c));
        }
    }
    const ALLOWED: &[&str] = &[
        "kk", "kkh", "gg", "ggh", "cc", "cch", "jj", "jjh", "TT", "TTh", "DD", "DDh", "NN", "tt",
        "tth", "dd", "ddh", "nn", "pp", "pph", "bb", "bbh", "mm", "yy", "rr", "ll", "vv", "ss",
        "zz", "dr", "mh", "nh", "lh",
    ];
    // Nasals may join any consonant, on either side.
    const NASALS: [char; 5] = ['G', 'J', 'N', 'n', 'm'];
    for cluster in consonant_clusters(hk) {
        if !ALLOWED.contains(&cluster)
            && !cluster.starts_with(NASALS)
            && !cluster.ends_with(NASALS)
        {
            return Err(Error::Conjunct(cluster.to_string()));
        }
    }
    Ok(())
}

/// Returns the validated Harvard-Kyoto spelling of a stem given in Devanagari
/// or Harvard-Kyoto.
pub fn normalize(stem: &str) -> Result<String, Error> {
    let stem = stem.trim();
    let hk = if translit::is_devanagari(stem) {
        translit::deva_to_hk(stem)
    } else {
        stem.to_string()
    };
    if hk.is_empty() {
        return Err(Error::Empty);
    }
    validate(&hk)?;
    Ok(hk)
}

/// Declines a stem given in Devanagari or Harvard-Kyoto.
pub fn decline(stem: &str, gender: Gender) -> Result<Vec<Case>, Error> {
    let word = normalize(stem)?;
    Ok(match gender {
        Gender::Masculine => masculine(&word),
        Gender::Feminine => feminine(&word),
        Gender::Neuter => neuter(&word),
    })
}

/// Joins a base to each of the endings.
fn join(base: &str, endings: &[&str]) -> Vec<String> {
    endings.iter().map(|e| format!("{base}{e}")).collect()
}

/// Replaces the last occurrence of `from`.
fn replace_last(word: &str, from: char, to: &str) -> String {
    match word.rfind(from) {
        Some(i) => format!("{}{to}", &word[..i]),
        None => word.to_string(),
    }
}

/// Lengthens a final `i` or `u`; other stems are unchanged.
fn lengthen_i_u(word: &str) -> String {
    match word.chars().last() {
        Some('i') => replace_last(word, 'i', "I"),
        Some('u') => replace_last(word, 'u', "U"),
        _ => word.to_string(),
    }
}

fn case(index: usize, singular: Vec<String>, plural: Vec<String>) -> Case {
    Case {
        name: NAMES[index],
        singular,
        plural,
    }
}

fn masculine(word: &str) -> Vec<Case> {
    // The word without its last lower-case vowel.
    let mut stripped = word.to_string();
    if let Some(i) = word.rfind(['a', 'e', 'i', 'o', 'u']) {
        stripped.remove(i);
    }

    let table: [(Vec<String>, Vec<String>); 7] = match word.chars().last() {
        Some('a') => {
            let long = replace_last(word, 'a', "A");
            let e = replace_last(word, 'a', "e");
            let genitive = || (join(word, &["ssa"]), join(&long, &["Na", "NaM"]));
            let mut fifth_plural = join(word, &["tto"]);
            fifth_plural.extend(join(&long, &["o", "u", "hi"]));
            fifth_plural.extend(join(&e, &["hi"]));
            for suffix in ["hinto", "sunto"] {
                fifth_plural.push(format!("{long}{suffix}"));
                fifth_plural.push(format!("{e}{suffix}"));
            }
            let mut fifth_singular = join(word, &["tto"]);
            fifth_singular.extend(join(&long, &["o", "u", "hi", "hinto"]));
            let mut seventh_singular = join(&stripped, &["e"]);
            seventh_singular.extend(join(word, &["mmi"]));
            [
                (join(&stripped, &["o"]), vec![long.clone()]),
                (join(word, &["M"]), vec![long.clone(), e.clone()]),
                (join(&e, &["Na", "NaM"]), join(&e, &["hi", "hiM", "hi~"])),
                genitive(),
                (fifth_singular, fifth_plural),
                genitive(),
                (seventh_singular, join(&e, &["su", "suM"])),
            ]
        }
        Some(ending @ ('i' | 'u')) => {
            let long = lengthen_i_u(word);
            let mut first_plural = if ending == 'i' {
                join(&stripped, &["a_u", "ao"])
            } else {
                join(&stripped, &["au", "ao"])
            };
            first_plural.push(long.clone());
            first_plural.extend(join(word, &["No"]));
            if ending == 'u' {
                first_plural.extend(join(&stripped, &["avo"]));
            }
            let mut second_plural = vec![long.clone()];
            second_plural.extend(join(word, &["No"]));
            let genitive = || (join(word, &["ssa", "No"]), join(&long, &["Na", "NaM"]));
            let mut fifth_singular = join(word, &["tto"]);
            fifth_singular.extend(join(&long, &["o", "u", "hinto"]));
            fifth_singular.extend(join(word, &["No"]));
            let mut fifth_plural = join(word, &["tto"]);
            fifth_plural.extend(join(&long, &["o", "u", "hinto", "sunto"]));
            [
                (vec![long.clone()], first_plural),
                (join(word, &["M"]), second_plural),
                (join(word, &["NA"]), join(&long, &["hi", "hiM", "hi~"])),
                genitive(),
                (fifth_singular, fifth_plural),
                genitive(),
                (join(word, &["mmi"]), join(&long, &["su", "suM"])),
            ]
        }
        // Only the accusative singular is defined for other endings.
        _ => {
            let mut table: [(Vec<String>, Vec<String>); 7] = Default::default();
            table[1].0 = join(word, &["M"]);
            table
        }
    };

    table
        .into_iter()
        .enumerate()
        .map(|(i, (sg, pl))| case(i, sg, pl))
        .collect()
}

/// Neuter nouns have their own first and second cases and are otherwise
/// declined like masculines.
fn neuter(word: &str) -> Vec<Case> {
    let plural_base = match word.chars().last() {
        Some('a') => replace_last(word, 'a', "A"),
        _ => lengthen_i_u(word),
    };
    let mut cases = masculine(word);
    for c in cases.iter_mut().take(2) {
        c.singular = join(word, &["M"]);
        c.plural = join(&plural_base, &["iM", "i~", "Ni"]);
    }
    cases
}

fn feminine(word: &str) -> Vec<Case> {
    let ending = word.chars().last();

    // Sets the last vowel of the word, short or long.
    let set_last_vowel = |to: char| {
        let mut out = word.to_string();
        if let Some(i) = word.rfind(['a', 'i', 'u', 'A', 'I', 'U']) {
            out.replace_range(i..i + 1, to.encode_utf8(&mut [0; 4]));
        }
        out
    };
    let (long, short) = match ending {
        Some('a' | 'A') => (set_last_vowel('A'), set_last_vowel('a')),
        Some('i' | 'I') => (set_last_vowel('I'), set_last_vowel('i')),
        Some('u' | 'U') => (set_last_vowel('U'), set_last_vowel('u')),
        _ => (word.to_string(), word.to_string()),
    };
    let is_long_a = ending == Some('A');
    let is_i_u = matches!(ending, Some('i' | 'I' | 'u' | 'U'));
    // Stems in I also take a form in -IA.
    let extra = (ending == Some('I')).then(|| format!("{word}A"));

    let trio = join(&long, &["", "u", "o"]);
    let (first_singular, first_plural) = if is_long_a {
        (vec![long.clone()], trio)
    } else if is_i_u {
        let mut singular = vec![long.clone()];
        singular.extend(extra);
        let mut plural = singular.clone();
        plural.extend(join(&long, &["u", "o"]));
        (singular, plural)
    } else {
        (trio.clone(), trio)
    };
    let oblique = if is_long_a {
        join(&long, &["a", "i", "e"])
    } else {
        join(&long, &["a", "A", "i", "e"])
    };
    let mut fifth_singular = join(&short, &["tto"]);
    fifth_singular.extend(oblique.iter().cloned());
    fifth_singular.extend(join(&long, &["o", "u", "hinto"]));
    let mut fifth_plural = join(&short, &["tto"]);
    fifth_plural.extend(join(&long, &["o", "u", "hinto", "sunto"]));
    let genitive_plural = join(&long, &["Na", "NaM"]);

    vec![
        case(0, first_singular, first_plural.clone()),
        case(1, join(&short, &["M"]), first_plural),
        case(2, oblique.clone(), join(&long, &["hi", "hiM", "hi~"])),
        case(3, oblique.clone(), genitive_plural.clone()),
        case(4, fifth_singular, fifth_plural),
        case(5, oblique.clone(), genitive_plural),
        case(6, oblique, join(&long, &["su", "suM"])),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masculine_a() {
        let t = decline("deva", Gender::Masculine).unwrap();
        assert_eq!(t[0].singular, ["devo"]);
        assert_eq!(t[0].plural, ["devA"]);
        assert_eq!(t[6].singular, ["deve", "devammi"]);
    }

    #[test]
    fn feminine_long_a() {
        let t = decline("माला", Gender::Feminine).unwrap();
        assert_eq!(t[1].singular, ["mAlaM"]);
        assert_eq!(t[0].plural, ["mAlA", "mAlAu", "mAlAo"]);
    }

    #[test]
    fn neuter_a() {
        let t = decline("vaNa", Gender::Neuter).unwrap();
        assert_eq!(t[0].plural, ["vaNAiM", "vaNAi~", "vaNANi"]);
        assert_eq!(t[2].singular, ["vaNeNa", "vaNeNaM"]);
    }

    #[test]
    fn aspirates_are_single_consonants() {
        for stem in ["ghara", "phala", "dukkha", "gimha", "चंद"] {
            assert!(normalize(stem).is_ok(), "{stem}");
        }
    }

    #[test]
    fn rejects_non_prakrit() {
        assert_eq!(normalize("  "), Err(Error::Empty));
        assert_eq!(normalize("RSi"), Err(Error::Character("R")));
        assert_eq!(normalize("bhakta"), Err(Error::Conjunct("kt".into())));
    }
}
