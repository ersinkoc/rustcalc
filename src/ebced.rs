//! Ebced (abjad) letter values: the classical Arabic table (hemze counts
//! like elif, 1). Latin/Turkish text is first transliterated to its Arabic
//! spelling — "Muhammed" is calculated as محمد (92), not letter by letter —
//! and anything without a value — punctuation, digits, vowel marks, shadda —
//! is skipped. This is the kebir (full) value; there is no sagir reduction.

/// The ebced value of one Arabic-script character, if it has one.
pub fn value(c: char) -> Option<u32> {
    Some(match c {
        // Arabic script, in ebced order 1–10, 20–90, 100–1000.
        'ا' | 'أ' | 'إ' | 'آ' | 'ٱ' | 'ء' => 1,
        'ب' | 'پ' => 2,
        'ج' | 'چ' => 3,
        'د' => 4,
        'ه' | 'ھ' | 'ہ' => 5,
        'و' | 'ؤ' => 6,
        'ز' | 'ژ' => 7,
        'ح' => 8,
        'ط' => 9,
        'ي' | 'ئ' | 'ى' => 10,
        'ك' | 'گ' => 20,
        'ل' => 30,
        'م' => 40,
        'ن' => 50,
        'س' => 60,
        'ع' => 70,
        'ف' => 80,
        'ص' => 90,
        'ق' => 100,
        'ر' => 200,
        'ش' => 300,
        'ت' | 'ة' => 400,
        'ث' => 500,
        'خ' => 600,
        'ذ' => 700,
        'ض' => 800,
        'ظ' => 900,
        'غ' => 1000,
        _ => return None,
    })
}

fn fold(c: char) -> char {
    // Turkish dotted/dotless i differ only in case folding, so match them
    // before lowercasing: İ folds to i, I to ı.
    match c {
        'İ' => 'i',
        'I' => 'ı',
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}

/// The Arabic spelling of `text`: Arabic characters pass through unchanged,
/// Latin letters are transliterated (ş = şın, ğ = gayın, pe = be, je = ze…).
/// shortcut: this is a heuristic — a word-initial vowel is elif, medial short
/// vowels are unwritten (as in Arabic script), long â/î/û keep their letter,
/// h is ح inside a word but ه at its end, and a doubled consonant is one
/// letter (shadda is unwritten) except in Allah. Spellings that keep a medial
/// elif (أمان) or use t for د (Mehmet) need Arabic input to total exactly;
/// upgrade with a lexicon if that ever matters.
pub fn transliterate(text: &str) -> String {
    fn emit(word: &[char], out: &mut String) {
        if word.is_empty() {
            return;
        }
        // الله keeps both lams; every other doubled consonant is one letter.
        if word.iter().collect::<String>() == "allah" {
            out.push_str("الله");
            return;
        }
        let mut prev: Option<char> = None;
        for (i, &c) in word.iter().enumerate() {
            let mapped = match c {
                'b' => Some('ب'),
                'p' => Some('پ'),
                'c' => Some('ج'),
                'ç' => Some('چ'),
                'd' => Some('د'),
                'f' => Some('ف'),
                'g' => Some('گ'),
                'ğ' => Some('غ'),
                'h' => Some(if i + 1 < word.len() { 'ح' } else { 'ه' }),
                'k' => Some('ك'),
                'l' => Some('ل'),
                'm' => Some('م'),
                'n' => Some('ن'),
                'q' => Some('ق'),
                'r' => Some('ر'),
                's' => Some('س'),
                'ş' => Some('ش'),
                't' => Some('ت'),
                'v' | 'w' => Some('و'),
                'y' => Some('ي'),
                'z' => Some('ز'),
                'j' => Some('ژ'),
                'a' | 'â' | 'e' | 'ı' | 'i' | 'o' | 'ö' | 'u' | 'ü' | 'î' | 'û' => {
                    if i == 0 {
                        Some('ا')
                    } else {
                        match c {
                            'â' => Some('ا'),
                            'î' => Some('ي'),
                            'û' => Some('و'),
                            _ => None, // short medial vowel: unwritten
                        }
                    }
                }
                _ => None,
            };
            // A doubled consonant (mm in Muhammed) is one Arabic letter.
            if prev == Some(c) && mapped.is_some() {
                continue;
            }
            prev = Some(c);
            if let Some(mapped) = mapped {
                out.push(mapped);
            }
        }
    }

    let mut out = String::new();
    let mut word: Vec<char> = Vec::new();
    for raw in text.chars() {
        if ('\u{0600}'..='\u{06FF}').contains(&raw) || ('\u{0750}'..='\u{077F}').contains(&raw) {
            emit(&word, &mut out);
            word.clear();
            out.push(raw);
        } else if raw.is_alphabetic() {
            word.push(fold(raw));
        } else {
            emit(&word, &mut out);
            word.clear();
        }
    }
    emit(&word, &mut out);
    out
}

/// Every letter of the Arabic spelling of `text` that has an ebced value, in
/// reading order, paired with that value.
pub fn breakdown(text: &str) -> Vec<(char, u32)> {
    transliterate(text)
        .chars()
        .filter_map(|c| value(c).map(|v| (c, v)))
        .collect()
}

/// The total (kebir) ebced value of `text`.
pub fn total(text: &str) -> u64 {
    breakdown(text).iter().map(|&(_, v)| u64::from(v)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_table_matches_the_classical_values() {
        // ابجد هوز حطي كلمن سعفص قرشت ثخذ ضظغ — the mnemonic order itself.
        let expected: [(char, u32); 28] = [
            ('ا', 1),
            ('ب', 2),
            ('ج', 3),
            ('د', 4),
            ('ه', 5),
            ('و', 6),
            ('ز', 7),
            ('ح', 8),
            ('ط', 9),
            ('ي', 10),
            ('ك', 20),
            ('ل', 30),
            ('م', 40),
            ('ن', 50),
            ('س', 60),
            ('ع', 70),
            ('ف', 80),
            ('ص', 90),
            ('ق', 100),
            ('ر', 200),
            ('ش', 300),
            ('ت', 400),
            ('ث', 500),
            ('خ', 600),
            ('ذ', 700),
            ('ض', 800),
            ('ظ', 900),
            ('غ', 1000),
        ];
        for (c, v) in expected {
            assert_eq!(value(c), Some(v), "{c}");
        }
        // Hemze counts like elif.
        assert_eq!(value('ء'), Some(1));
    }

    #[test]
    fn known_words_match_their_documented_values() {
        assert_eq!(total("الله"), 66); // Allah
        assert_eq!(total("محمد"), 92); // Muhammed: 40+8+40+4
        assert_eq!(total("آدم"), 45); // Âdem: 1+4+40
        assert_eq!(total("ش"), 300);
    }

    #[test]
    fn latin_text_is_calculated_as_its_arabic_spelling() {
        // Turkish/Latin input totals by its Arabic spelling, not per letter.
        assert_eq!(transliterate("Muhammed"), "محمد");
        assert_eq!(transliterate("Allah"), "الله");
        assert_eq!(transliterate("Adem"), "ادم");
        assert_eq!(total("Muhammed"), 92);
        assert_eq!(total("Allah"), 66);
        assert_eq!(total("Adem"), 45);
        assert_eq!(total("ALLAH"), 66); // case does not matter
        assert_eq!(
            breakdown("Allah"),
            [('ا', 1), ('ل', 30), ('ل', 30), ('ه', 5)]
        );
        // Latin letters keep their Ottoman values.
        assert_eq!(total("ş"), 300);
        assert_eq!(total("Ş"), 300);
        assert_eq!(total("ç"), 3);
        assert_eq!(total("ğ"), 1000);
        assert_eq!(total("Ğ"), 1000);
        assert_eq!(total("g"), 20);
        assert_eq!(transliterate("Şükrü"), "شكر");
        // A doubled consonant is one Arabic letter (shadda is unwritten);
        // Allah is the exception above.
        assert_eq!(transliterate("Hakkı"), "حك");
    }

    #[test]
    fn hemze_counts_like_elif() {
        assert_eq!(total("ء"), 1);
        assert_eq!(total("رءوف"), 287); // 200 + 1 + 6 + 80
        assert!(breakdown("رءوف").contains(&('ء', 1)));
    }

    #[test]
    fn unvalued_characters_are_skipped_not_counted() {
        assert_eq!(total(""), 0);
        assert_eq!(total("123 !?."), 0);
        assert_eq!(breakdown("a-b"), [('ا', 1), ('ب', 2)]);
        // Vowel marks and shadda carry no value of their own.
        assert_eq!(total("بِسْمِ"), total("بسم"));
        assert_eq!(total("محمّد"), 92);
        // Arabic input passes through transliteration unchanged.
        assert_eq!(transliterate("محمد"), "محمد");
    }
}
