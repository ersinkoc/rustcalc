package com.hic000.ebcedcalc;

import java.util.ArrayList;
import java.util.List;

/**
 * Ebced (abjad) values — a port of src/ebced.rs in the desktop app.
 * Latin/Turkish text is transliterated to its Arabic spelling first
 * (Muhammed is محمد = 92, Allah is الله = 66); hemze counts like elif (1).
 * shortcut: the transliteration is a heuristic (word-initial vowel is elif,
 * medial short vowels unwritten, h is ح inside a word but ه at its end,
 * doubled consonants collapse except in Allah); keep it in sync with the
 * Rust version when either side changes.
 */
public final class Ebced {

    public static final class Letter {
        public final char ch;
        public final int value;

        Letter(char ch, int value) {
            this.ch = ch;
            this.value = value;
        }
    }

    private Ebced() {
    }

    /** The ebced value of one Arabic-script character, or -1 if it has none. */
    public static int value(char c) {
        switch (c) {
            case 'ا': case 'أ': case 'إ': case 'آ': case 'ٱ': case 'ء':
                return 1;
            case 'ب': case 'پ':
                return 2;
            case 'ج': case 'چ':
                return 3;
            case 'د':
                return 4;
            case 'ه': case 'ھ': case 'ہ':
                return 5;
            case 'و': case 'ؤ':
                return 6;
            case 'ز': case 'ژ':
                return 7;
            case 'ح':
                return 8;
            case 'ط':
                return 9;
            case 'ي': case 'ئ': case 'ى':
                return 10;
            case 'ك': case 'گ':
                return 20;
            case 'ل':
                return 30;
            case 'م':
                return 40;
            case 'ن':
                return 50;
            case 'س':
                return 60;
            case 'ع':
                return 70;
            case 'ف':
                return 80;
            case 'ص':
                return 90;
            case 'ق':
                return 100;
            case 'ر':
                return 200;
            case 'ش':
                return 300;
            case 'ت': case 'ة':
                return 400;
            case 'ث':
                return 500;
            case 'خ':
                return 600;
            case 'ذ':
                return 700;
            case 'ض':
                return 800;
            case 'ظ':
                return 900;
            case 'غ':
                return 1000;
            default:
                return -1;
        }
    }

    private static char fold(char c) {
        // Turkish dotted/dotless i differ only in case folding.
        if (c == 'İ') {
            return 'i';
        }
        if (c == 'I') {
            return 'ı';
        }
        return Character.toLowerCase(c);
    }

    private static boolean isArabicBlock(char c) {
        return (c >= '\u0600' && c <= '\u06FF') || (c >= '\u0750' && c <= '\u077F');
    }

    /** The Arabic spelling of `text`; Arabic characters pass through unchanged. */
    public static String transliterate(String text) {
        StringBuilder out = new StringBuilder();
        List<Character> word = new ArrayList<>();
        for (int i = 0; i < text.length(); i++) {
            char raw = text.charAt(i);
            if (isArabicBlock(raw)) {
                emit(word, out);
                word.clear();
                out.append(raw);
            } else if (Character.isLetter(raw)) {
                word.add(fold(raw));
            } else {
                emit(word, out);
                word.clear();
            }
        }
        emit(word, out);
        return out.toString();
    }

    private static void emit(List<Character> word, StringBuilder out) {
        if (word.isEmpty()) {
            return;
        }
        // Allah keeps both lams; every other doubled consonant is one letter.
        StringBuilder joined = new StringBuilder();
        for (char c : word) {
            joined.append(c);
        }
        if (joined.toString().equals("allah")) {
            out.append("الله");
            return;
        }
        Character prev = null;
        for (int i = 0; i < word.size(); i++) {
            char c = word.get(i);
            Character mapped;
            switch (c) {
                case 'b': mapped = 'ب'; break;
                case 'p': mapped = 'پ'; break;
                case 'c': mapped = 'ج'; break;
                case 'ç': mapped = 'چ'; break;
                case 'd': mapped = 'د'; break;
                case 'f': mapped = 'ف'; break;
                case 'g': mapped = 'گ'; break;
                case 'ğ': mapped = 'غ'; break;
                case 'h': mapped = i + 1 < word.size() ? 'ح' : 'ه'; break;
                case 'k': mapped = 'ك'; break;
                case 'l': mapped = 'ل'; break;
                case 'm': mapped = 'م'; break;
                case 'n': mapped = 'ن'; break;
                case 'q': mapped = 'ق'; break;
                case 'r': mapped = 'ر'; break;
                case 's': mapped = 'س'; break;
                case 'ş': mapped = 'ش'; break;
                case 't': mapped = 'ت'; break;
                case 'v': case 'w': mapped = 'و'; break;
                case 'y': mapped = 'ي'; break;
                case 'z': mapped = 'ز'; break;
                case 'j': mapped = 'ژ'; break;
                case 'a': case 'â': case 'e': case 'ı': case 'i':
                case 'o': case 'ö': case 'u': case 'ü': case 'î': case 'û':
                    if (i == 0) {
                        mapped = 'ا';
                    } else if (c == 'â') {
                        mapped = 'ا';
                    } else if (c == 'î') {
                        mapped = 'ي';
                    } else if (c == 'û') {
                        mapped = 'و';
                    } else {
                        mapped = null; // short medial vowel: unwritten
                    }
                    break;
                default:
                    mapped = null;
                    break;
            }
            if (mapped != null && prev != null && prev.charValue() == c) {
                continue; // doubled consonant: one Arabic letter
            }
            prev = c;
            if (mapped != null) {
                out.append(mapped.charValue());
            }
        }
    }

    /** Every valued letter of the Arabic spelling of `text`, in reading order. */
    public static List<Letter> breakdown(String text) {
        String arabic = transliterate(text);
        List<Letter> parts = new ArrayList<>();
        for (int i = 0; i < arabic.length(); i++) {
            char c = arabic.charAt(i);
            int v = value(c);
            if (v >= 0) {
                parts.add(new Letter(c, v));
            }
        }
        return parts;
    }

    /** The total (kebir) ebced value of `text`. */
    public static long total(String text) {
        long sum = 0;
        for (Letter part : breakdown(text)) {
            sum += part.value;
        }
        return sum;
    }
}
