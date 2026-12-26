//! Devanagari <-> Harvard-Kyoto transliteration.
//!
//! Covers the subset needed for Prakrit stems and follows the conventions of
//! Aksharamukha, including the `_` hiatus marker (`deva_i` is देवइ, `devai`
//! is देवै).

/// Harvard-Kyoto spelling and Devanagari consonant.
const CONSONANTS: &[(&str, &str)] = &[
    ("k", "क"), ("kh", "ख"), ("g", "ग"), ("gh", "घ"), ("G", "ङ"),
    ("c", "च"), ("ch", "छ"), ("j", "ज"), ("jh", "झ"), ("J", "ञ"),
    ("T", "ट"), ("Th", "ठ"), ("D", "ड"), ("Dh", "ढ"), ("N", "ण"),
    ("t", "त"), ("th", "थ"), ("d", "द"), ("dh", "ध"), ("n", "न"),
    ("p", "प"), ("ph", "फ"), ("b", "ब"), ("bh", "भ"), ("m", "म"),
    ("y", "य"), ("r", "र"), ("l", "ल"), ("v", "व"), ("z", "श"),
    ("S", "ष"), ("s", "स"), ("h", "ह"), ("L", "ळ"), ("Z", "ऴ"),
    // Nukta letters.
    ("q", "\u{958}"), ("qh", "\u{959}"), ("g2", "\u{95A}"), ("z2", "\u{95B}"),
    ("r3", "\u{95C}"), ("r3h", "\u{95D}"), ("f", "\u{95E}"), ("Y", "\u{95F}"),
    ("n2", "\u{929}"), ("r2", "\u{931}"),
];

/// Harvard-Kyoto spelling, independent vowel, vowel sign.
const VOWELS: &[(&str, &str, &str)] = &[
    ("a", "अ", ""), ("A", "आ", "ा"), ("i", "इ", "ि"), ("I", "ई", "ी"),
    ("u", "उ", "ु"), ("U", "ऊ", "ू"), ("R", "ऋ", "ृ"), ("RR", "ॠ", "ॄ"),
    ("lR", "ऌ", "ॢ"), ("lRR", "ॡ", "ॣ"), ("e", "ए", "े"), ("ai", "ऐ", "ै"),
    ("o", "ओ", "ो"), ("au", "औ", "ौ"), ("E", "ऎ", "ॆ"), ("O", "ऒ", "ॊ"),
    ("aE", "ऍ", "ॅ"), ("aO", "ऑ", "ॉ"),
];

/// Signs, digits and punctuation. Where two spellings share a Devanagari
/// character, the first one is used when reading Devanagari.
const OTHERS: &[(&str, &str)] = &[
    ("M", "ं"), ("H", "ः"), ("~", "ँ"), ("'", "ऽ"), ("Q", "\u{93C}"),
    (".", "।"), ("..", "॥"), ("|", "।"), ("||", "॥"),
    ("0", "०"), ("1", "१"), ("2", "२"), ("3", "३"), ("4", "४"),
    ("5", "५"), ("6", "६"), ("7", "७"), ("8", "८"), ("9", "९"),
];

const VIRAMA: char = '्';
const NUKTA: char = '\u{93C}';
const OM: char = 'ॐ';

/// True if the text holds any character from the Devanagari block.
pub fn is_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{900}'..='\u{97F}').contains(&c))
}

fn single(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let first = chars.next();
    match chars.next() {
        None => first,
        Some(_) => None,
    }
}

/// The precomposed form of a consonant followed by a nukta.
fn with_nukta(c: char) -> Option<char> {
    Some(match c {
        'क' => '\u{958}',
        'ख' => '\u{959}',
        'ग' => '\u{95A}',
        'ज' => '\u{95B}',
        'ड' => '\u{95C}',
        'ढ' => '\u{95D}',
        'फ' => '\u{95E}',
        'य' => '\u{95F}',
        'न' => '\u{929}',
        'र' => '\u{931}',
        'ळ' => '\u{934}',
        _ => return None,
    })
}

fn consonant_hk(c: char) -> Option<&'static str> {
    CONSONANTS.iter().find(|(_, d)| single(d) == Some(c)).map(|(hk, _)| *hk)
}

/// Devanagari to Harvard-Kyoto. Other characters pass through unchanged.
pub fn deva_to_hk(text: &str) -> String {
    let mut chars: Vec<char> = Vec::with_capacity(text.len() / 3);
    for c in text.chars() {
        if c == '\u{200C}' || c == '\u{200D}' {
            continue;
        }
        if c == NUKTA {
            if let Some(last) = chars.last_mut() {
                if let Some(composed) = with_nukta(*last) {
                    *last = composed;
                    continue;
                }
            }
        }
        chars.push(c);
    }

    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // What the previous character left behind: an `a` sound, or a consonant
    // with its vowel cancelled.
    let (mut after_a, mut after_dead) = (false, false);
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        let (was_a, was_dead) = (after_a, after_dead);
        (after_a, after_dead) = (false, false);
        if let Some(hk) = consonant_hk(c) {
            // `_` keeps a dead stop and a following h from reading as an aspirate.
            let stop = matches!(out.as_bytes().last(), Some(b'k' | b'g' | b'c' | b'j' | b'T' | b'D' | b't' | b'd' | b'p' | b'b'));
            if was_dead && stop && hk == "h" {
                out.push('_');
            }
            out.push_str(hk);
            let next = chars.get(i).copied();
            if next == Some(VIRAMA) {
                i += 1;
                after_dead = true;
            } else if let Some(v) = next.and_then(sign_hk) {
                out.push_str(v);
                i += 1;
            } else {
                out.push('a');
                after_a = true;
            }
        } else if let Some((hk, _, _)) = VOWELS.iter().find(|(_, v, _)| single(v) == Some(c)) {
            // Mark hiatus where `a` + `i`/`u` would read back as a diphthong.
            if was_a && matches!(*hk, "i" | "u") {
                out.push('_');
            }
            out.push_str(hk);
            after_a = *hk == "a";
        } else if let Some(hk) = sign_hk(c) {
            // A vowel sign with no consonant to carry it reads as the vowel.
            if was_dead {
                out.push('_');
            }
            out.push_str(hk);
        } else if c == OM {
            if was_dead {
                out.push('_');
            }
            out.push_str("oM");
        } else if let Some((hk, _)) = OTHERS.iter().find(|(_, d)| single(d) == Some(c)) {
            out.push_str(hk);
        } else if c == VIRAMA {
            after_dead = was_dead;
        } else {
            out.push(c);
        }
    }
    out
}

/// The vowel written by a Devanagari vowel sign.
fn sign_hk(c: char) -> Option<&'static str> {
    VOWELS.iter().find(|(_, _, m)| single(m) == Some(c)).map(|(hk, _, _)| *hk)
}

#[derive(Clone, Copy)]
enum Token {
    Consonant(&'static str),
    Vowel(&'static str, &'static str),
    Other(&'static str),
}

/// Longest Harvard-Kyoto spelling at the start of `src`.
fn match_at(src: &str) -> Option<(usize, Token)> {
    let mut best: Option<(usize, Token)> = None;
    let mut consider = |key: &str, token: Token| {
        if src.starts_with(key) && best.is_none_or(|(n, _)| key.len() > n) {
            best = Some((key.len(), token));
        }
    };
    for &(hk, d) in CONSONANTS {
        consider(hk, Token::Consonant(d));
    }
    for &(hk, v, m) in VOWELS {
        consider(hk, Token::Vowel(v, m));
    }
    for &(hk, d) in OTHERS {
        consider(hk, Token::Other(d));
    }
    best
}

/// Harvard-Kyoto to Devanagari. Other characters pass through unchanged.
pub fn hk_to_deva(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    let mut rest = text;
    // True while the last thing written is a consonant still awaiting a vowel.
    let mut open = false;
    while let Some(c) = rest.chars().next() {
        // `_` is consumed after a consonant, or before a short i or u.
        if c == '_' {
            let next = &rest[1..];
            let before_i_u = next.starts_with('i') || next.starts_with('u');
            if open || before_i_u {
                if open {
                    out.push(VIRAMA);
                    open = false;
                }
                rest = next;
                continue;
            }
        }
        let Some((len, token)) = match_at(rest) else {
            if open {
                out.push(VIRAMA);
                open = false;
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };
        rest = &rest[len..];
        match token {
            Token::Vowel(_, sign) if open => {
                out.push_str(sign);
                open = false;
                continue;
            }
            _ if open => out.push(VIRAMA),
            _ => {}
        }
        open = false;
        match token {
            Token::Consonant(d) => {
                out.push_str(d);
                open = true;
            }
            Token::Vowel(v, _) => out.push_str(v),
            Token::Other(d) => out.push_str(d),
        }
    }
    if open {
        out.push(VIRAMA);
    }
    ligate_om(out)
}

/// A free-standing `oM` is written with the single sign ॐ.
fn ligate_om(text: String) -> String {
    if !text.contains("ओं") {
        return text;
    }
    let joins = |c: char| ('\u{900}'..='\u{97F}').contains(&c) || c == '\u{200C}' || c == '\u{200D}';
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == 'ओ'
            && chars.get(i + 1) == Some(&'ं')
            && (i == 0 || chars[i - 1] == VIRAMA || !joins(chars[i - 1]))
            && chars.get(i + 2).is_none_or(|&c| !joins(c))
        {
            out.push(OM);
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for (hk, deva) in [("deva", "देव"), ("mAlA", "माला"), ("muNa_u", "मुणउ"), ("dukkhaM", "दुक्खं")] {
            assert_eq!(hk_to_deva(hk), deva);
            assert_eq!(deva_to_hk(deva), hk);
        }
    }

    #[test]
    fn signs_and_hiatus() {
        assert_eq!(hk_to_deva("muNIhi~"), "मुणीहिँ");
        assert_eq!(hk_to_deva("devai"), "देवै");
        assert_eq!(hk_to_deva("deva_i"), "देवइ");
        assert_eq!(hk_to_deva("oM"), "ॐ");
        assert_eq!(deva_to_hk("ब्ह"), "b_ha");
    }
}
