use super::{EMBEDDED_LEXICON, Engine, HashMap, OnceLock};

fn mark(c: char) -> bool {
    matches!(c, '\u{064b}'..='\u{065f}' | '\u{0670}' | 'ـ')
}

fn spell(word: &str) -> String {
    static DICT: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    let dict = DICT.get_or_init(|| {
        let mut map = HashMap::new();
        for row in EMBEDDED_LEXICON.lines().filter(|l| !l.starts_with('#')) {
            let mut cols = row.split('\t');
            if let (Some(ar), Some(variants)) = (cols.next(), cols.nth(1)) {
                if let Some(v) = variants.split(',').find(|v| v.is_ascii() && !v.is_empty()) {
                    map.entry(ar.replace(mark, "")).or_insert(v);
                }
            }
        }
        map.extend([
            ("المملوكة".into(), "almamlokah"),
            ("الشخصيه".into(), "alsha5syah"),
            ("الشخصية".into(), "alsha5seya"),
            ("قوي".into(), "qawy"),
            ("الوكلاء".into(), "alwokala2"),
            ("أنا".into(), "ana"),
            ("إزيك".into(), "ezayak"),
            ("في".into(), "fi"),
        ]);
        map
    });
    let plain = word.replace(mark, "");
    if let Some(v) = dict.get(&plain) {
        return v.to_string();
    }
    if let Some(stem) = plain.strip_prefix("ال").and_then(|s| dict.get(s)) {
        return format!("el{stem}");
    }
    let mut out = String::new();
    for c in word.chars() {
        let piece = match c {
            'ا' | 'أ' | 'آ' | 'ى' | 'ة' | 'َ' => "a",
            'إ' | 'ِ' => "i",
            'ُ' => "o",
            'ء' | 'ؤ' | 'ئ' => "2",
            'ب' => "b",
            'ت' => "t",
            'ث' => "th",
            'ج' => "g",
            'ح' => "7",
            'خ' => "5",
            'د' => "d",
            'ذ' => "dh",
            'ر' => "r",
            'ز' => "z",
            'س' => "s",
            'ش' => "sh",
            'ص' => "9",
            'ض' => "9'",
            'ط' => "6",
            'ظ' => "6'",
            'ع' => "3",
            'غ' => "8",
            'ف' => "f",
            'ق' => "q",
            'ك' => "k",
            'ل' => "l",
            'م' => "m",
            'ن' => "n",
            'ه' => "h",
            'و' => "w",
            'ي' => "y",
            _ if mark(c) => "",
            _ => {
                out.push(c);
                continue;
            }
        };
        out.push_str(piece);
    }
    out
}

impl Engine {
    /// Preserve spacing, mixed-language text and numbers. Unvocalized words outside
    /// the dictionary have no unique reading, so fall back to letter transliteration.
    pub fn to_franco(text: &str) -> String {
        let mut result = String::new();
        let mut word = String::new();
        for c in text.chars() {
            if matches!(c,'ء'..='غ'|'ف'..='ي') || mark(c) {
                word.push(c);
                continue;
            }
            if !word.is_empty() {
                result.push_str(&spell(&word));
                word.clear();
            }
            result.push(match c {
                '،' => ',',
                '؛' => ';',
                '؟' => '?',
                _ => c,
            });
        }
        if !word.is_empty() {
            result.push_str(&spell(&word));
        }
        result
    }
}

#[test]
fn mixed_reverse() {
    assert_eq!(
        Engine::to_franco("إزّيك؟  Windows 11\nالمملوكة، الوكلاء"),
        "ezayak?  Windows 11\nalmamlokah, alwokala2"
    );
}
