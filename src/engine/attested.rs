//! Score independently attested Arabic spellings when no exact Franco entry exists.
//! Keep sorted UTF-8 data in the shared read-only image. No per-editor heap index.
const WORDS: &[u8] = include_bytes!("../../data/arabic-frequency.tsv");

pub(super) fn count(word: &str) -> u32 {
    let mut lines = WORDS;
    while !lines.is_empty() {
        let mid = lines.len() / 2;
        let start = lines[..mid]
            .iter()
            .rposition(|b| *b == b'\n')
            .map_or(0, |n| n + 1);
        let end = mid
            + lines[mid..]
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(lines.len() - mid);
        let line = &lines[start..end];
        let Some(tab) = line.iter().position(|b| *b == b'\t') else {
            return 0;
        };
        match word.as_bytes().cmp(&line[..tab]) {
            std::cmp::Ordering::Less => lines = &lines[..start],
            std::cmp::Ordering::Greater => lines = lines.get(end + 1..).unwrap_or_default(),
            std::cmp::Ordering::Equal => {
                return std::str::from_utf8(&line[tab + 1..])
                    .unwrap_or_default()
                    .trim()
                    .parse()
                    .unwrap_or_default();
            }
        }
    }
    0
}

// Supply attested related forms before resorting to a phonetic guess.
pub(super) fn alternatives(word: &str, extras: &mut Vec<(String, i32)>) {
    if word.contains(' ') || word.chars().count() < 3 {
        return;
    }
    let mut offer = |form: String| {
        let n = count(&form);
        if n > 0 && form != word {
            extras.push((form, 155 + n.ilog2() as i32));
        }
    };
    let stem = word.strip_prefix("ال").unwrap_or(word);
    if word != stem {
        offer(stem.to_owned())
    } else {
        offer(format!("ال{stem}"))
    }
    if let Some(base) = word.strip_suffix('ة').or_else(|| word.strip_suffix('ه')) {
        for suffix in ["", "ة", "ه", "ات", "ين", "ون", "تين"] {
            offer(format!("{base}{suffix}"))
        }
        if let Some(bare) = base.strip_prefix("ال") {
            offer(bare.to_owned());
            offer(format!("{bare}ة"))
        }
    }
    if let Some(base) = stem.strip_suffix("اء") {
        for suffix in ["ائنا", "ائهم", "ائكم", "اؤنا", "اؤهم", "اؤكم"] {
            offer(format!("{base}{suffix}"))
        }
    }
    for prefix in ["و", "ب", "ف"] {
        offer(format!("{prefix}{word}"))
    }
    for suffix in ["ة", "ي", "ات", "ين", "ون", "ها", "هم", "نا", "ك", "ه"] {
        offer(format!("{word}{suffix}"))
    }
    // Informal feminine ending and possessive forms of final hamza. Place
    // these below attested spellings but above raw letter substitutions.
    if let Some(base) = word.strip_suffix('ة') {
        extras.push((format!("{base}ه"), 152));
    }
    if let Some(base) = stem.strip_suffix("اء").filter(|b| b.chars().count() >= 3) {
        for suffix in [
            "ائي", "ائنا", "اؤنا", "ائهم", "اؤهم", "ائها", "اؤها", "ائكم", "اؤكم",
        ] {
            extras.push((format!("{base}{suffix}"), 146));
        }
    }
}

pub(super) fn has_prefix(prefix: &str) -> bool {
    if prefix.is_empty() {
        return true;
    }
    let needle = prefix.as_bytes();
    let mut lo = 0usize;
    let mut hi = WORDS.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = WORDS[..mid]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |n| n + 1);
        let end = mid
            + WORDS[mid..]
                .iter()
                .position(|&b| b == b'\n')
                .unwrap_or(WORDS.len() - mid);
        let line = &WORDS[start..end];
        let tab = line.iter().position(|&b| b == b'\t').unwrap_or(line.len());
        let word = &line[..tab];
        if word.starts_with(needle) {
            return true;
        }
        if word < needle {
            lo = (end + 1).min(hi);
        } else {
            hi = start;
        }
    }
    false
}

pub(super) fn has_prefix_or_clitic(prefix: &str) -> bool {
    if has_prefix(prefix) {
        return true;
    }
    if let Some(rest) = prefix.strip_prefix("لل") {
        return rest.is_empty() || has_prefix(&format!("ال{rest}"));
    }
    for p in ['و', 'ب', 'ف', 'ك'] {
        if let Some(rest) = prefix.strip_prefix(p) {
            return rest.is_empty() || has_prefix(rest);
        }
    }
    false
}

pub(super) fn score(word: &str, penalty: i32) -> i32 {
    let freq = count(word);
    if freq == 0 {
        for clitic in ['و', 'ب', 'ف', 'ك'] {
            if let Some(rest) = word.strip_prefix(clitic)
                && rest.chars().count() >= 3
                && rest.chars().next() != Some(clitic)
            {
                let cf = count(rest);
                if cf > 0 {
                    return 216 + (cf.ilog2() as i32).min(12) - penalty;
                }
            }
        }
        if let Some(rest) = word.strip_prefix("لل")
            && rest.chars().count() >= 3
        {
            let cf = count(&format!("ال{rest}"));
            if cf > 0 {
                return 216 + (cf.ilog2() as i32).min(12) - penalty;
            }
        }
        // Rare inflections of a common stem are still evidence. In particular
        // subtitles have few formal feminine adjectives and nisba forms.
        for suffix in ["ية", "ة", "ات", "ين", "ون"] {
            if let Some(stem) = word.strip_suffix(suffix)
                && stem.chars().count() >= 4
                && count(stem) >= 50
            {
                return 211 - penalty;
            }
        }
        if let Some(stem) = word.strip_prefix("ال")
            && count(stem) >= 50
        {
            return 207 - penalty;
        }
        return 138 - penalty;
    }
    // Cap the contribution of frequency so a common unrelated word cannot win
    // simply because its letters are cheaper to omit.
    225 + (freq.ilog2() as i32).min(14) * 2 - penalty
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorted_and_searchable() {
        let mut previous = "";
        for row in std::str::from_utf8(WORDS).unwrap().lines() {
            let (word, n) = row.split_once('\t').unwrap();
            assert!(previous < word);
            assert_eq!(count(word), n.parse::<u32>().unwrap());
            previous = word;
        }
        assert_eq!(count("وكلء"), 0);
        assert!(count("المملوكة") > 0);
        assert!(has_prefix("الاصط"));
        assert!(has_prefix("الاصطناعي"));
        assert!(!has_prefix("الستينع"));
        assert!(has_prefix_or_clitic("والاصطنا"));
        assert!(has_prefix_or_clitic("للاصطنا"));
    }
}
