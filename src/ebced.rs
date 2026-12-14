//! Ebced (abjad) letter values: the classical Arabic table, plus Latin
//! letters folded to their Ottoman/Arabic counterparts (pe = be,
//! çim = cim, je = ze, gaf = kef, ğ = gayın). Anything without a value —
//! punctuation, digits, vowel marks, shadda — is skipped, never zero-counted
//! as a letter. This is the kebir (full) value; there is no sagir reduction.

/// The ebced value of one character, if it has one.
pub fn value(c: char) -> Option<u32> {
    // Turkish dotted/dotless i differ only in case folding, so match them
    // before lowercasing: I/ı are elif (1), İ/i are yâ (10).
    let c = match c {
        'İ' => 'i',
        'I' => 'ı',
        _ => c.to_lowercase().next().unwrap_or(c),
    };
    Some(match c {
        // Arabic script, in ebced order 1–10, 20–90, 100–1000.
        'ا' | 'أ' | 'إ' | 'آ' | 'ٱ' => 1,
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
        // Latin/Turkish, folded to the letter above with the same sound.
        'a' | 'â' | 'ı' => 1,
        'b' | 'p' => 2,
        'c' | 'ç' => 3,
        'd' => 4,
        'e' | 'h' => 5,
        'o' | 'ö' | 'u' | 'ü' | 'v' => 6,
        'z' | 'j' => 7,
        'i' | 'y' => 10,
        'g' | 'k' => 20,
        'l' => 30,
        'm' => 40,
        'n' => 50,
        's' => 60,
        'f' => 80,
        'r' => 200,
        'ş' => 300,
        't' => 400,
        'ğ' => 1000,
        _ => return None,
    })
}

/// Every letter of `text` that has an ebced value, in reading order, paired
/// with that value. The original character is kept for display.
pub fn breakdown(text: &str) -> Vec<(char, u32)> {
    text.chars()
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
    }

    #[test]
    fn known_words_match_their_documented_values() {
        assert_eq!(total("الله"), 66); // Allah
        assert_eq!(total("محمد"), 92); // Muhammed: 40+8+40+4
        assert_eq!(total("آدم"), 45); // Âdem: 1+4+40
        // Latin letters are counted as written, so "Allah" keeps its second
        // 'a' (Arabic الله has no elif there) and totals 67, not 66.
        assert_eq!(total("Allah"), 67);
        assert_eq!(total("Muhammed"), 141);
        assert_eq!(total("ش"), 300);
    }

    #[test]
    fn latin_and_turkish_letters_fold_to_their_ottoman_counterparts() {
        assert_eq!(value('ş'), Some(300));
        assert_eq!(value('Ş'), Some(300));
        assert_eq!(value('ç'), Some(3));
        assert_eq!(value('p'), Some(2));
        assert_eq!(value('j'), Some(7));
        assert_eq!(value('ğ'), Some(1000));
        assert_eq!(value('Ğ'), Some(1000));
        assert_eq!(value('g'), Some(20));
        assert_eq!(value('ı'), Some(1));
        assert_eq!(value('I'), Some(1));
        assert_eq!(value('İ'), Some(10));
        assert_eq!(value('i'), Some(10));
        assert_eq!(value('ö'), Some(6));
        assert_eq!(value('ü'), Some(6));
    }

    #[test]
    fn unvalued_characters_are_skipped_not_counted() {
        assert_eq!(total(""), 0);
        assert_eq!(total("123 !?."), 0);
        assert_eq!(breakdown("a-b"), [('a', 1), ('b', 2)]);
        // Vowel marks and shadda carry no value of their own.
        assert_eq!(total("بِسْمِ"), total("بسم"));
        assert_eq!(total("محمّد"), 92);
        // Case does not change a Latin letter's value.
        assert_eq!(total("ALLAH"), 67);
    }
}
