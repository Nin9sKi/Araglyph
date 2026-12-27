//! Independent, 100% offline Rust Arabizi-to-Arabic transliteration engine.
//!
//! Zero external runtime dependencies, zero COM servers, zero telemetry.
//! Combines:
//! 1. Curated Egyptian, Modern Standard, and Colloquial Arabic lexicon (`data/lexicon.tsv`).
//! 2. Exact, phonetic-skeleton, and consonant-skeleton fuzzy variation matching.
//! 3. Arabic morphological prefix/suffix segmentation (proclitics, enclitics, negation).
//! 4. Weighted position-aware phonetic beam-search transducer for out-of-vocabulary words.
//! 5. Context-aware Arabic bigram reranking (`data/bigrams.tsv`).

mod assist;
mod attested;
mod reverse;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
use windows::{Win32::Foundation::E_INVALIDARG, core::*};

const EMBEDDED_LEXICON: &str = include_str!("../data/lexicon.tsv");
const EMBEDDED_BIGRAMS: &str = include_str!("../data/bigrams.tsv");

#[derive(Clone, Debug)]
pub struct EngineStats {
    pub lexicon_entries: usize,
    pub variant_keys: usize,
    pub bigram_pairs: usize,
    pub loaded_from_disk: bool,
}

#[derive(Clone)]
struct LexEntry {
    arabic: String,
    score: i32,
}

#[derive(Clone)]
struct SkeletonEntry {
    arabic: String,
    variant_norm: String,
    score: i32,
}

struct EngineData {
    exact_ci: HashMap<String, Vec<LexEntry>>,
    exact_cs: HashMap<String, Vec<LexEntry>>,
    skeleton: HashMap<String, Vec<SkeletonEntry>>,
    consonants: HashMap<String, Vec<SkeletonEntry>>,
    bigrams: HashMap<(String, String), i32>,
    prefixes: Vec<String>,
    stats: EngineStats,
}

static SHARED_ENGINE: OnceLock<Arc<EngineData>> = OnceLock::new();

#[derive(Clone)]
pub struct Engine {
    data: Arc<EngineData>,
}

impl Engine {
    /// Connects to (or lazily initializes) the embedded standalone Rust engine.
    /// Runs completely in-process with zero external services or network access.
    pub fn connect() -> Result<Self> {
        let data = SHARED_ENGINE.get_or_init(|| Arc::new(load_engine_data()));
        Ok(Self {
            data: Arc::clone(data),
        })
    }

    pub fn stats(&self) -> EngineStats {
        self.data.stats.clone()
    }

    pub fn prefixes(&self) -> &[String] {
        &self.data.prefixes
    }

    pub fn query(&self, token: &str) -> Result<Vec<String>> {
        self.query_with_context(token, None, 15)
    }

    pub fn query_with_context(
        &self,
        token: &str,
        prev_arabic: Option<&str>,
        limit: usize,
    ) -> Result<Vec<String>> {
        validate(token)?;
        let cap = limit.clamp(1, 15);
        let trimmed = token.trim();
        if trimmed.is_empty() {
            return Ok(vec![]);
        }

        // Handle multi-word phrases cleanly (e.g., CLI evaluation or pasted segments)
        if trimmed.contains(char::is_whitespace) {
            return Ok(self.transliterate_phrase(trimmed, prev_arabic, cap));
        }

        // Separate trailing ASCII punctuation if present (e.g. "ezayak?", "ahlan,")
        let (core, punct) = split_trailing_punct(trimmed);
        if core.is_empty() {
            return Ok(vec![]);
        }

        let candidates = self.query_single_word(core, prev_arabic, cap);
        if punct.is_empty() {
            Ok(candidates)
        } else {
            let ar_punct = map_arabic_punct_str(punct);
            Ok(candidates
                .into_iter()
                .map(|c| format!("{c}{ar_punct}"))
                .collect())
        }
    }

    fn transliterate_phrase(
        &self,
        phrase: &str,
        initial_prev: Option<&str>,
        limit: usize,
    ) -> Vec<String> {
        let words: Vec<&str> = phrase.split_whitespace().collect();
        if words.is_empty() {
            return vec![];
        }
        let mut prev = initial_prev.map(str::to_owned);
        let mut top_out = Vec::with_capacity(words.len());
        let mut alt_out = Vec::with_capacity(words.len());
        let mut has_alt = false;

        for word in words {
            let (core, punct) = split_trailing_punct(word);
            let ar_punct = map_arabic_punct_str(punct);
            let list = if core.is_empty() {
                vec![]
            } else {
                self.query_single_word(core, prev.as_deref(), 3)
            };
            if let Some(first) = list.first() {
                prev = Some(first.clone());
                top_out.push(format!("{first}{ar_punct}"));
                if let Some(second) = list.get(1) {
                    has_alt = true;
                    alt_out.push(format!("{second}{ar_punct}"));
                } else {
                    alt_out.push(format!("{first}{ar_punct}"));
                }
            } else {
                prev = None;
                top_out.push(word.to_owned());
                alt_out.push(word.to_owned());
            }
        }

        let mut results = vec![top_out.join(" ")];
        if has_alt && limit > 1 {
            let second = alt_out.join(" ");
            if second != results[0] {
                results.push(second);
            }
        }
        results.truncate(limit);
        results
    }

    pub(crate) fn protect_first(&self, raw: &str, first: &str, history: &str) -> bool {
        let key = raw.to_ascii_lowercase();
        if key
            .as_bytes()
            .windows(3)
            .any(|v| v[0] == v[1] && v[1] == v[2])
            || laughter(&key).is_some()
        {
            return true;
        }
        if !history.is_empty()
            && self.data.bigrams.contains_key(&(
                history
                    .split_whitespace()
                    .next_back()
                    .unwrap_or_default()
                    .to_owned(),
                first.to_owned(),
            ))
        {
            return true;
        }
        if let Some(entries) = self.data.exact_ci.get(&key) {
            // Multiple competing meanings (e.g. el3alam -> العالم/العلم, elgama3a -> الجماعة/الجامعة,
            // el7al -> الحل/الحال) stay open for local AI context ranking unless explicitly pinned.
            return entries.len() == 1 || entries.iter().any(|e| e.score >= 114);
        }
        ["al", "el"].iter().any(|prefix| {
            key.strip_prefix(prefix).is_some_and(|stem| {
                self.data
                    .exact_ci
                    .get(stem)
                    .is_some_and(|v| v.len() == 1 || v.iter().any(|e| e.score >= 114))
            })
        })
    }

    fn query_single_word(&self, raw: &str, prev_arabic: Option<&str>, limit: usize) -> Vec<String> {
        let key = raw.to_ascii_lowercase();
        if let Some(n) = laughter(&key) {
            let mut values = vec![
                "ه".repeat(n),
                "ه".repeat(key.len()),
                "ها".repeat(key.len() / 2),
                "ههههه".to_string(),
            ];
            let mut seen = HashSet::new();
            values.retain(|v| seen.insert(v.clone()));
            values.truncate(limit);
            return values;
        }
        // Keep the expressive spelling, the ordinary word, and the full-length
        // stretch. Reduce only a trailing run with a known shorter spelling.
        if let Some(last) = key.chars().last().filter(char::is_ascii_alphabetic) {
            let stem = key.trim_end_matches(last);
            let run = key.len() - stem.len();
            if !stem.is_empty() && run >= 4 {
                for kept in [1, 2] {
                    let base = &key[..stem.len() + kept];
                    if !self.data.exact_ci.contains_key(base) {
                        continue;
                    }
                    let mut values = self.query_single_word(base, prev_arabic, limit.max(2));
                    let Some(word) = values.first() else { break };
                    let Some(end) = word.chars().last() else {
                        break;
                    };
                    let repeat = match end {
                        'ى' => 'ي',
                        'ة' | 'ه' if last == 'a' => 'ا',
                        c if ('ء'..='ي').contains(&c) => c,
                        _ => break,
                    };
                    let full = format!("{word}{}", repeat.to_string().repeat(run - kept));
                    let short = format!("{word}{}", repeat.to_string().repeat((run - kept).min(6)));
                    if full != short {
                        values.insert(1, full)
                    }
                    values.insert(0, short);
                    values.truncate(limit);
                    return values;
                }
            }
        }
        // Pure multi-digit numbers (e.g., 123, 2026) -> Arabic-Indic + Western numerals
        if raw.len() >= 2 && raw.bytes().all(|b| b.is_ascii_digit()) {
            let mut out = Vec::new();
            // Check explicit lexicon first (e.g. "555")
            if let Some(hits) = self.data.exact_ci.get(raw) {
                for h in hits {
                    if !out.contains(&h.arabic) {
                        out.push(h.arabic.clone());
                    }
                }
            }
            let indic = to_arabic_indic_digits(raw);
            if !out.contains(&indic) {
                out.push(indic);
            }
            if !out.contains(&raw.to_owned()) {
                out.push(raw.to_owned());
            }
            out.truncate(limit);
            return out;
        }

        let normalized_hyphen = crate::normalize(raw, &self.data.prefixes);
        let lower_raw = raw.to_ascii_lowercase();
        let lower_norm = normalized_hyphen.to_ascii_lowercase();

        let mut scores: HashMap<String, i32> = HashMap::new();

        // 1. Exact case-sensitive hits (acronyms like ISA, S3, LOL, WB, PLZ, B4)
        if let Some(hits) = self.data.exact_cs.get(raw) {
            for h in hits {
                add_score(&mut scores, h.arabic.clone(), h.score + 260);
            }
        }

        // 2. Exact case-insensitive hits (raw and hyphen-normalized)
        for key in [&lower_raw, &lower_norm] {
            if let Some(hits) = self.data.exact_ci.get(key.as_str()) {
                for h in hits {
                    add_score(&mut scores, h.arabic.clone(), h.score + 240);
                }
            }
        }

        let exact = !scores.is_empty();
        // Stretched chat vowels and emphatic letters must not drown out a known spelling.
        if !exact
            && lower_norm
                .as_bytes()
                .windows(3)
                .any(|t| t[0].is_ascii_alphabetic() && t[0] == t[1] && t[1] == t[2])
        {
            for max_run in [2, 1] {
                let mut last = None;
                let mut run = 0;
                let collapsed: String = lower_norm
                    .chars()
                    .filter(|&c| {
                        run = if Some(c) == last { run + 1 } else { 1 };
                        last = Some(c);
                        !c.is_ascii_alphabetic() || run <= max_run
                    })
                    .collect();
                if let Some(hits) = self.data.exact_ci.get(&collapsed) {
                    for h in hits {
                        add_score(&mut scores, h.arabic.clone(), h.score + 210);
                    }
                    break;
                }
            }
        }

        // 3. Phonetic skeleton & fuzzy spelling variation matching
        let query_skel = phonetic_key(&lower_norm);
        if let Some(hits) = self.data.skeleton.get(&query_skel) {
            for h in hits {
                let dist = edit_distance(&lower_norm, &h.variant_norm) as i32;
                let max_dist = if lower_norm.len() <= 4 { 2 } else { 4 };
                if dist <= max_dist {
                    let bonus = (185 - dist * 16).max(85);
                    add_score(&mut scores, h.arabic.clone(), h.score + bonus);
                }
            }
        }

        // 4. Consonant-skeleton match (handles dropped short vowels like shkrn, dlw2ty, m3lsh)
        let query_cons = consonant_key(&lower_norm);
        if query_cons.len() >= 3
            && let Some(hits) = self.data.consonants.get(&query_cons)
        {
            for h in hits {
                let dist = edit_distance(&lower_norm, &h.variant_norm) as i32;
                if dist <= 3 && h.variant_norm.len() >= lower_norm.len() {
                    let bonus = (140 - dist * 16).max(65);
                    add_score(&mut scores, h.arabic.clone(), h.score + bonus);
                }
            }
        }

        // 5. Intelligent morphological prefix + stem + suffix segmentation
        if lower_norm.len() >= 3 {
            self.collect_morphological(&lower_norm, &mut |arabic, score| {
                add_score(&mut scores, arabic, score);
            });
        }

        // 6. Weighted phonetic beam-search transducer (handles ALL unseen words, slang & names)
        // Score the same alternatives regardless of popup size. Absolute beam scores
        // grow with input length, so compare the distance from the best path instead.
        let mut extras = Vec::new();
        if !exact || scores.len() < limit {
            let beam = transliterate_beam(&lower_norm, 88);
            // Egyptian speakers often use a single o for long و in passive
            // participles (ma7doda, mafto7a). Keep both readings for ambiguous forms.
            let bare = lower_norm
                .strip_prefix("el")
                .or_else(|| lower_norm.strip_prefix("al"))
                .unwrap_or(&lower_norm);
            let passive = bare.starts_with('m')
                && bare.len() >= 5
                && bare
                    .rfind(['o', 'u'])
                    .is_some_and(|i| i >= 3 && (1..=3).contains(&(bare.len() - i - 1)));
            let best = beam.first().map_or(0, |entry| entry.1);
            for (arabic, bscore) in beam {
                let penalty = 4 * (best - bscore);
                let mut adjusted = attested::score(&arabic, penalty);
                if adjusted > 138 {
                    let stem = arabic.strip_prefix("ال").unwrap_or(&arabic);
                    if passive
                        && stem.trim_end_matches(['ة', 'ه']).chars().rev().nth(1) == Some('و')
                    {
                        adjusted += 22;
                    }
                    if bare.ends_with("at") && arabic.ends_with("ات") {
                        adjusted += 12;
                    }
                    // Preserve an explicitly written medial vowel before the last
                    // consonant in longer forms (e.g. ...any vs ...ny).
                    if bare.ends_with('y')
                        && bare.len() >= 5
                        && bare.as_bytes()[bare.len() - 3] == b'a'
                        && stem.chars().rev().nth(2) == Some('ا')
                    {
                        adjusted += 12;
                    }
                    if bare.starts_with("ta") && bare.ends_with("e2") && stem.ends_with("يق") {
                        adjusted += 14;
                    }
                }
                if exact || adjusted <= 138 {
                    let weak_hamza = lower_norm.ends_with("a2")
                        && arabic.ends_with('ء')
                        && !arabic.ends_with("اء");
                    if !weak_hamza {
                        extras.push((arabic.clone(), adjusted));
                    }
                }
                if !exact {
                    add_score(&mut scores, arabic, adjusted);
                }
            }
        }

        // Rank trusted matches first. Fill spare slots only after the winner is settled.
        if scores.values().any(|score| *score >= 190) {
            scores.retain(|_, score| *score > 138);
        }

        // 7. Context-aware Arabic bigram reranking
        if let Some(prev) = prev_arabic
            && !prev.is_empty()
        {
            for (cand, score) in scores.iter_mut() {
                if let Some(&boost) = self.data.bigrams.get(&(prev.to_owned(), cand.clone())) {
                    // A common phrase can resolve ambiguity, but must not displace
                    // an exact dictionary entry with a speculative letter sequence.
                    *score += boost.saturating_mul(2).clamp(0, 40);
                }
            }
        }

        let mut ranked: Vec<(String, i32)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.len().cmp(&b.0.len()))
                .then_with(|| a.0.cmp(&b.0))
        });

        if ranked.len() < limit {
            if let Some((word, _)) = ranked.first() {
                attested::alternatives(word, &mut extras);
            }
            extras.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            ranked.extend(extras);
        }
        let mut out = Vec::with_capacity(limit);
        let mut seen = HashSet::new();
        for (cand, _) in ranked {
            if seen.insert(cand.clone()) {
                out.push(cand);
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }

    fn collect_morphological(&self, word: &str, add: &mut impl FnMut(String, i32)) {
        // Proclitic table: (arabizi_prefix, arabic_prefix, priority_penalty)
        const PROCLITICS: &[(&str, &str, i32)] = &[
            ("wel", "وال", 4),
            ("wal", "وال", 4),
            ("bel", "بال", 4),
            ("bal", "بال", 6),
            ("fel", "فال", 4),
            ("fal", "فال", 6),
            ("lel", "لل", 4),
            ("lal", "لل", 6),
            ("kel", "كال", 8),
            ("kal", "كال", 8),
            ("abdel", "عبد ال", 4),
            ("3abdel", "عبد ال", 4),
            ("abou", "أبو ", 6),
            ("abo", "أبو ", 6),
            ("el", "ال", 2),
            ("al", "ال", 2),
            ("ha", "ه", 8),
            ("7a", "ح", 8),
            ("ma", "م", 10),
            ("we", "و", 6),
            ("wa", "و", 6),
            ("be", "ب", 6),
            ("bi", "ب", 6),
            ("fe", "ف", 6),
            ("fi", "ف", 6),
            ("le", "ل", 6),
            ("li", "ل", 6),
            ("w", "و", 8),
            ("b", "ب", 8),
            ("f", "ف", 8),
            ("l", "ل", 8),
        ];

        // Enclitic suffix table: (arabizi_suffix, arabic_suffix, penalty)
        const ENCLITICS: &[(&str, &str, i32)] = &[
            ("hom", "هم", 6),
            ("hum", "هم", 6),
            ("kom", "كم", 6),
            ("kum", "كم", 6),
            ("een", "ين", 6),
            ("in", "ين", 8),
            ("ni", "ني", 6),
            ("ny", "ني", 6),
            ("ha", "ها", 6),
            ("na", "نا", 6),
            ("ak", "ك", 6),
            ("ek", "ك", 6),
            ("oh", "ه", 8),
            ("sh", "ش", 6),
            ("at", "ات", 8),
            ("et", "ت", 10),
            ("k", "ك", 10),
            ("o", "ه", 10),
            ("y", "ي", 10),
            ("i", "ي", 10),
        ];

        // 1. Prefix + known stem
        for &(p_lat, p_ar, pen) in PROCLITICS {
            let is_article = matches!(
                p_lat,
                "el" | "al"
                    | "wel"
                    | "wal"
                    | "bel"
                    | "bal"
                    | "fel"
                    | "fal"
                    | "lel"
                    | "lal"
                    | "kel"
                    | "kal"
                    | "abdel"
                    | "3abdel"
                    | "abou"
                    | "abo"
            );
            let min_stem = if is_article { 2 } else { 3 };
            // A complete dictionary word such as "lessa" should not be split
            // into an implicit one-letter preposition and "essa" (story).
            if p_lat.len() == 1 && self.data.exact_ci.contains_key(word) {
                continue;
            }
            if let Some(stem) = word.strip_prefix(p_lat)
                && stem.len() >= min_stem
            {
                self.lookup_stem(stem, !is_article, |stem_ar, stem_score| {
                    let joined = join_arabic_prefix(p_ar, stem_ar);
                    add(joined, stem_score + 165 - pen);
                });

                // Egyptian ma-...-sh circumfix negation (e.g. ma3rafsh, mab7ebsh)
                if p_lat == "ma"
                    && let Some(inner) = stem.strip_suffix("sh")
                    && inner.len() >= 2
                {
                    self.lookup_stem(inner, false, |stem_ar, stem_score| {
                        let base = stem_ar.trim_start_matches(['أ', 'ا']);
                        add(format!("م{base}ش"), stem_score + 170);
                        add(format!("ما {stem_ar}ش"), stem_score + 150);
                    });
                }
            }
        }

        // 2. Known stem + suffix
        for &(s_lat, s_ar, pen) in ENCLITICS {
            if let Some(stem) = word.strip_suffix(s_lat)
                && stem.len() >= 3
            {
                self.lookup_stem(stem, true, |stem_ar, stem_score| {
                    if stem_ar.starts_with("ال") {
                        return;
                    }
                    let joined = join_arabic_suffix(stem_ar, s_ar);
                    add(joined, stem_score + 155 - pen);
                });
            }
        }

        // 3. Prefix + known stem + suffix (e.g. welketabak, bel3arabi, felbeit)
        for &(p_lat, p_ar, p_pen) in PROCLITICS {
            if let Some(after_p) = word.strip_prefix(p_lat)
                && after_p.len() >= 4
            {
                for &(s_lat, s_ar, s_pen) in ENCLITICS {
                    if let Some(stem) = after_p.strip_suffix(s_lat)
                        && stem.len() >= 3
                    {
                        self.lookup_stem(stem, true, |stem_ar, stem_score| {
                            if stem_ar.starts_with("ال") {
                                return;
                            }
                            let with_p = join_arabic_prefix(p_ar, stem_ar);
                            let full = join_arabic_suffix(&with_p, s_ar);
                            add(full, stem_score + 145 - p_pen - s_pen);
                        });
                    }
                }
            }
        }
    }

    fn lookup_stem(&self, stem: &str, exact_only: bool, mut cb: impl FnMut(&str, i32)) {
        if let Some(hits) = self.data.exact_ci.get(stem) {
            for h in hits.iter().take(2) {
                if !h.arabic.contains(' ') {
                    cb(&h.arabic, h.score);
                }
            }
            return;
        }
        if exact_only {
            return;
        }
        let skel = phonetic_key(stem);
        if let Some(hits) = self.data.skeleton.get(&skel) {
            for h in hits.iter().take(2) {
                if !h.arabic.contains(' ') {
                    let dist = edit_distance(stem, &h.variant_norm) as i32;
                    if dist <= 2 {
                        cb(&h.arabic, h.score - dist * 12);
                    }
                }
            }
        }
    }
}

fn add_score(scores: &mut HashMap<String, i32>, arabic: String, score: i32) {
    if arabic.is_empty() {
        return;
    }
    scores
        .entry(arabic)
        .and_modify(|s| {
            if score > *s {
                *s = score;
            }
        })
        .or_insert(score);
}

fn join_arabic_prefix(prefix: &str, stem: &str) -> String {
    if prefix == "لل" && stem.starts_with("ال") {
        return format!("لل{}", &stem["ال".len()..]);
    }
    if prefix == "ال" && stem.starts_with("ال") {
        return stem.to_owned();
    }
    if prefix.ends_with("ال") && stem.starts_with("ال") {
        let lead = &prefix[..prefix.len() - "ال".len()];
        return format!("{lead}{stem}");
    }
    format!("{prefix}{stem}")
}

fn join_arabic_suffix(stem: &str, suffix: &str) -> String {
    if let Some(base) = stem.strip_suffix('ة') {
        return format!("{base}ت{suffix}");
    }
    if let Some(base) = stem.strip_suffix('ى') {
        return format!("{base}ا{suffix}");
    }
    format!("{stem}{suffix}")
}

fn laughter(key: &str) -> Option<usize> {
    if key.len() >= 4 && key.bytes().all(|b| b == b'h') {
        return Some(key.len());
    }
    (key.len() >= 4
        && key.len() % 2 == 0
        && key
            .as_bytes()
            .chunks_exact(2)
            .all(|pair| matches!(pair, b"ha" | b"he" | b"hi")))
    .then_some((key.len() / 2 * 3).min(crate::LIMIT))
}

fn split_trailing_punct(s: &str) -> (&str, &str) {
    let idx = s
        .rfind(|c: char| !matches!(c, '?' | '!' | ',' | '.' | ';' | ':'))
        .map(|i| i + s[i..].chars().next().map_or(0, char::len_utf8))
        .unwrap_or(0);
    (&s[..idx], &s[idx..])
}

pub fn map_arabic_punct_char(c: char) -> char {
    match c {
        '?' => '؟',
        ',' => '،',
        ';' => '؛',
        _ => c,
    }
}

fn map_arabic_punct_str(s: &str) -> String {
    s.chars().map(map_arabic_punct_char).collect()
}

fn to_arabic_indic_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap_or(c),
            _ => c,
        })
        .collect()
}

fn phonetic_key(s: &str) -> String {
    let mut raw = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if rest.starts_with("3'") || rest.starts_with("gh") {
            raw.push('8');
            i += 2;
        } else if rest.starts_with("7'") || rest.starts_with("kh") {
            raw.push('5');
            i += 2;
        } else if rest.starts_with("6'") || rest.starts_with("dh") {
            raw.push('Z');
            i += 2;
        } else if rest.starts_with("9'") {
            raw.push('D');
            i += 2;
        } else if rest.starts_with("sh") || rest.starts_with("ch") {
            raw.push('S');
            i += 2;
        } else if rest.starts_with("th") {
            raw.push('T');
            i += 2;
        } else if rest.starts_with("ph") {
            raw.push('f');
            i += 2;
        } else if rest.starts_with("ee")
            || rest.starts_with("ei")
            || rest.starts_with("ey")
            || rest.starts_with("iy")
        {
            raw.push('i');
            i += 2;
        } else if rest.starts_with("oo") || rest.starts_with("ou") || rest.starts_with("uw") {
            raw.push('u');
            i += 2;
        } else if rest.starts_with("aa") {
            raw.push('a');
            i += 2;
        } else if let Some(c) = rest.chars().next() {
            match c {
                'y' if i == 0 => raw.push('y'),
                'y' | 'e' | 'i' => raw.push('i'),
                'o' | 'u' => raw.push('u'),
                'q' => raw.push('2'),
                'j' => raw.push('g'),
                'c' => raw.push('k'),
                'p' => raw.push('b'),
                'v' => raw.push('f'),
                '-' | '\'' => {}
                other if other.is_ascii() => raw.push(other),
                _ => {}
            }
            i += c.len_utf8();
        } else {
            break;
        }
    }
    // Collapse consecutive duplicate characters (ezzayak == ezayyak == ezayak)
    let mut collapsed = String::with_capacity(raw.len());
    let mut prev = '\0';
    for c in raw.chars() {
        if c != prev {
            collapsed.push(c);
            prev = c;
        }
    }
    collapsed
}

fn consonant_key(s: &str) -> String {
    let pk = phonetic_key(s);
    let mut out = String::with_capacity(pk.len());
    for (idx, c) in pk.chars().enumerate() {
        if matches!(c, 'a' | 'i' | 'u') {
            if idx == 0 {
                out.push('V');
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<u8> = a.bytes().collect();
    let b: Vec<u8> = b.bytes().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Weighted position-aware phonetic beam-search transducer for out-of-vocabulary Arabizi words.
/// Keeps both a prefix-attested track (against the sorted Arabic frequency table) and an
/// unconstrained phonetic track so real long Arabic words are never pruned by noisy paths
/// while unseen slang and proper nouns still transliterate smoothly.
fn transliterate_beam(word: &str, limit: usize) -> Vec<(String, i32)> {
    const RAW_BEAM: usize = 24;
    const ATTESTED_BEAM: usize = 64;
    if word.is_empty() {
        return vec![];
    }

    // Tokenize Arabizi digraphs and numeric characters cleanly
    let tokens = tokenize_arabizi(word);
    if tokens.is_empty() {
        return vec![];
    }

    let has_article_prefix = tokens.first().is_some_and(|t| {
        matches!(
            *t,
            "el" | "al"
                | "wel"
                | "wal"
                | "bel"
                | "bal"
                | "fel"
                | "fal"
                | "lel"
                | "lal"
                | "kel"
                | "kal"
        )
    });

    let mut states: Vec<(String, i32)> = vec![(String::new(), 0)];
    let n = tokens.len();

    for (idx, tok) in tokens.iter().enumerate() {
        let is_start = idx == 0;
        let is_stem_start = is_start || (idx == 1 && has_article_prefix);
        let is_end = idx + 1 == n;
        let next_tok = tokens.get(idx + 1).copied();
        let choices = grapheme_choices(tok, is_start, is_stem_start, is_end, next_tok);
        let mut next_map: HashMap<String, i32> = HashMap::new();

        for (prefix, score) in &states {
            for &(ar, delta) in choices {
                // Avoid emitting duplicate consecutive Alif/Ya/Waw noise
                if !ar.is_empty()
                    && let (Some(last), Some(first)) = (prefix.chars().last(), ar.chars().next())
                    && last == first
                    && matches!(last, 'ا' | 'أ' | 'إ' | 'ة')
                {
                    continue;
                }
                let mut cand = String::with_capacity(prefix.len() + ar.len());
                cand.push_str(prefix);
                cand.push_str(ar);
                let new_score = score + delta;
                next_map
                    .entry(cand)
                    .and_modify(|s| {
                        if new_score > *s {
                            *s = new_score;
                        }
                    })
                    .or_insert(new_score);
            }
        }

        let mut next_vec: Vec<(String, i32)> = next_map.into_iter().collect();
        next_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut kept: Vec<(String, i32)> = Vec::with_capacity(RAW_BEAM + ATTESTED_BEAM);
        let mut attested_count = 0usize;
        for (rank, entry) in next_vec.into_iter().enumerate() {
            if rank < RAW_BEAM {
                if attested::has_prefix_or_clitic(&entry.0) {
                    attested_count += 1;
                }
                kept.push(entry);
            } else if attested_count < ATTESTED_BEAM && attested::has_prefix_or_clitic(&entry.0) {
                attested_count += 1;
                kept.push(entry);
            }
        }
        states = kept;
    }

    states.retain(|(s, _)| !s.is_empty());
    states.truncate(limit);
    states
}

fn tokenize_arabizi(word: &str) -> Vec<&str> {
    let mut out = Vec::with_capacity(word.len());
    let mut i = 0;
    let bytes = word.as_bytes();
    while i < bytes.len() {
        let rest = &word[i..];
        // Compound definite article at word start ("wel"/"bel"/"fel"/"lel"/"kel" + >= 2 chars)
        if i == 0
            && bytes.len() >= 5
            && let Some(prefix) = [
                "wel", "wal", "bel", "bal", "fel", "fal", "lel", "lal", "kel", "kal",
            ]
            .into_iter()
            .find(|p| rest.starts_with(p))
        {
            out.push(&word[0..prefix.len()]);
            i += prefix.len();
            continue;
        }
        // Definite article at word start ("el"/"al" when followed by >= 2 chars)
        if i == 0 && bytes.len() >= 4 && (rest.starts_with("el") || rest.starts_with("al")) {
            out.push(&word[0..2]);
            i += 2;
            continue;
        }
        // Two-character Arabizi digraphs
        if let Some(digraph) = [
            "3'", "6'", "7'", "9'", "a'", "e'", "sh", "ch", "kh", "gh", "th", "dh", "ph", "aa",
            "ee", "ei", "ey", "ii", "oo", "ou", "ay", "aw", "ah",
        ]
        .into_iter()
        .find(|d| rest.starts_with(d))
        {
            out.push(&word[i..i + digraph.len()]);
            i += digraph.len();
            continue;
        }
        // Collapse doubled consonants into a single token (shadda is unwritten in everyday Arabic)
        if i + 1 < bytes.len()
            && bytes[i] == bytes[i + 1]
            && bytes[i].is_ascii_alphabetic()
            && !matches!(bytes[i], b'a' | b'e' | b'i' | b'o' | b'u')
        {
            out.push(&word[i..i + 1]);
            i += 2;
            continue;
        }
        out.push(&word[i..i + 1]);
        i += 1;
    }
    out
}

fn grapheme_choices(
    tok: &str,
    is_start: bool,
    is_stem_start: bool,
    is_end: bool,
    next_tok: Option<&str>,
) -> &'static [(&'static str, i32)] {
    match tok {
        "wel" | "wal" if is_start => &[("وال", 14)],
        "bel" | "bal" if is_start => &[("بال", 14)],
        "fel" | "fal" if is_start => &[("فال", 14)],
        "lel" | "lal" if is_start => &[("لل", 14)],
        "kel" | "kal" if is_start => &[("كال", 14)],
        "el" | "al" if is_start => &[("ال", 14), ("إل", 2)],
        "3'" | "gh" | "8" => &[("غ", 12), ("ق", 2)],
        "7'" | "kh" | "5" => &[("خ", 13)],
        "6'" | "dh" => &[("ظ", 10), ("ذ", 10), ("ض", 6)],
        "9'" => &[("ض", 12), ("ظ", 6)],
        "a'" => &[("أ", 10), ("ع", 6)],
        "e'" => &[("إ", 10), ("ع", 6)],
        "sh" => &[("ش", 13)],
        "ch" => &[("ش", 11), ("تش", 8)],
        "th" => &[("ث", 10), ("ت", 9), ("ذ", 6)],
        "ph" => &[("ف", 12)],
        "aa" if is_end => &[("ا", 12), ("اء", 11), ("آ", 6)],
        "aa" => &[("ا", 12), ("آ", 6)],
        "ee" | "ei" | "ey" | "ii" => &[("ي", 12)],
        "oo" | "ou" => &[("و", 12)],
        "ay" => &[("اي", 10), ("ي", 7)],
        "aw" => &[("او", 10), ("و", 7)],
        "ah" if is_end => &[("ة", 13), ("ه", 9), ("ا", 5)],
        "ah" => &[("اه", 10), ("ه", 10), ("ح", 6)],
        "2" if is_start => &[("أ", 11), ("ق", 10), ("إ", 10), ("ا", 8)],
        "2" if is_stem_start => &[("أ", 11), ("ا", 11), ("إ", 10), ("ق", 10)],
        "2" if is_end => &[("ق", 10), ("ء", 10), ("أ", 8), ("ئ", 7)],
        "2" => &[("ق", 10), ("أ", 9), ("ئ", 8), ("ء", 7), ("ؤ", 8), ("ا", 6)],
        "3" => &[("ع", 13)],
        "4" => &[("ش", 7), ("٤", 4)],
        "6" => &[("ط", 12), ("ت", 5)],
        "7" => &[("ح", 13)],
        "9" => &[("ص", 11), ("ق", 8)],
        "a" if is_start => &[("أ", 11), ("ا", 10), ("ع", 3)],
        "a" if is_stem_start => &[("أ", 10), ("ا", 10), ("", 10), ("إ", 8)],
        "a" if is_end => &[("ة", 11), ("ا", 10), ("ى", 7), ("اة", 7)],
        "a" if next_tok == Some("2") => &[("ا", 11), ("", 10)],
        "a" => &[("", 10), ("ا", 9)],
        "e" if is_start => &[("إ", 10), ("ا", 9), ("أ", 7)],
        "e" if is_stem_start => &[("ا", 11), ("إ", 10), ("", 10), ("أ", 8), ("ي", 6)],
        "e" if is_end => &[("ي", 10), ("ه", 8), ("ة", 7)],
        "e" => &[("", 10), ("ي", 7)],
        "i" if is_start => &[("إ", 11), ("ا", 9)],
        "i" if is_stem_start => &[("ا", 11), ("إ", 10), ("ي", 9), ("", 8)],
        "i" if is_end => &[("ي", 13), ("ى", 5)],
        "i" => &[("ي", 10), ("", 8)],
        "o" if is_start => &[("أو", 10), ("أ", 9), ("ا", 7)],
        "o" if is_stem_start => &[("أ", 10), ("أو", 9), ("ا", 9), ("و", 9), ("", 9)],
        "o" if is_end => &[("و", 11), ("ه", 9)],
        "o" => &[("و", 10), ("", 10)],
        "u" if is_start => &[("أو", 9), ("أ", 9), ("ا", 7)],
        "u" if is_stem_start => &[("أ", 10), ("أو", 9), ("ا", 9), ("و", 9), ("", 9)],
        "u" if is_end => &[("و", 11), ("ه", 7)],
        "u" => &[("و", 10), ("", 10)],
        "b" | "p" => &[("ب", 12)],
        "t" if is_end => &[("ت", 12), ("ة", 8), ("ط", 5)],
        "t" => &[("ت", 12), ("ط", 7)],
        "g" => &[("ج", 12), ("غ", 6)],
        "j" => &[("ج", 12)],
        "h" if is_end => &[("ه", 11), ("ة", 10), ("ح", 6)],
        "h" => &[("ه", 11), ("ح", 8)],
        "d" => &[("د", 12), ("ض", 7), ("ذ", 5)],
        "r" => &[("ر", 13)],
        "z" => &[("ز", 11), ("ذ", 7), ("ظ", 6)],
        "s" => &[("س", 12), ("ص", 10)],
        "f" | "v" => &[("ف", 12)],
        "q" => &[("ق", 12), ("ك", 5)],
        "k" => &[("ك", 12), ("ق", 6)],
        "c" if matches!(next_tok, Some("e" | "i" | "y" | "ee" | "ei" | "ey" | "ii")) => {
            &[("س", 12), ("ك", 8)]
        }
        "c" => &[("ك", 12), ("س", 7)],
        "l" => &[("ل", 13)],
        "m" => &[("م", 13)],
        "n" => &[("ن", 13)],
        "w" => &[("و", 12)],
        "y" if is_end => &[("ي", 13), ("ى", 7)],
        "y" => &[("ي", 12)],
        "x" if is_start => &[("اكس", 11), ("كس", 10)],
        "x" => &[("كس", 11)],
        "'" => &[("ع", 7), ("ء", 6), ("", 5)],
        "-" => &[("", 5), (" ", 4)],
        _ => &[("", 0)],
    }
}

fn data_dir_candidates() -> Vec<PathBuf> {
    if cfg!(test) {
        return Vec::new();
    }
    let mut dirs = Vec::new();
    if let Some(mod_dir) = current_module_dir() {
        dirs.push(mod_dir.join("data"));
    } else if let Ok(directory) = crate::maintenance::install_dir() {
        dirs.push(directory.join("data"));
    }
    dirs
}

fn current_module_dir() -> Option<PathBuf> {
    use windows::Win32::{Foundation::HMODULE, System::LibraryLoader::*};
    unsafe {
        let mut module = HMODULE::default();
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(current_module_dir as *const () as *const u16),
            &mut module,
        )
        .ok()?;
        let mut buf = [0u16; 520];
        let len = GetModuleFileNameW(Some(module), &mut buf) as usize;
        if len == 0 || len >= buf.len() {
            return None;
        }
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
        path.parent().map(Path::to_path_buf)
    }
}

fn load_engine_data() -> EngineData {
    let mut disk_lex = None;
    let mut disk_bi = None;
    for dir in data_dir_candidates() {
        let lex_p = dir.join("lexicon.tsv");
        let bi_p = dir.join("bigrams.tsv");
        if lex_p.is_file()
            && let Ok(lex_str) = fs::read_to_string(&lex_p)
            && !lex_str.trim().is_empty()
        {
            disk_lex = Some(lex_str);
            disk_bi = fs::read_to_string(&bi_p).ok();
            break;
        }
    }

    let loaded_from_disk = disk_lex.is_some();
    let lex_src = disk_lex.as_deref().unwrap_or(EMBEDDED_LEXICON);
    let bi_src = disk_bi.as_deref().unwrap_or(EMBEDDED_BIGRAMS);

    let mut exact_ci: HashMap<String, Vec<LexEntry>> = HashMap::new();
    let mut exact_cs: HashMap<String, Vec<LexEntry>> = HashMap::new();
    let mut skeleton: HashMap<String, Vec<SkeletonEntry>> = HashMap::new();
    let mut consonants: HashMap<String, Vec<SkeletonEntry>> = HashMap::new();
    let mut lexicon_entries = 0usize;
    let mut variant_keys = 0usize;

    for line in lex_src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let (Some(arabic), Some(score_s), Some(variants_s)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let score: i32 = score_s.trim().parse().unwrap_or(90);
        let arabic = arabic.trim().to_owned();
        if arabic.is_empty() {
            continue;
        }
        lexicon_entries += 1;

        for raw_v in variants_s.split(',') {
            let v = raw_v.trim();
            if v.is_empty() || !v.is_ascii() {
                continue;
            }
            variant_keys += 1;
            let lower = v.to_ascii_lowercase();
            let has_upper = v.bytes().any(|b| b.is_ascii_uppercase());
            if has_upper {
                push_unique_lex(exact_cs.entry(v.to_owned()).or_default(), &arabic, score);
            }
            push_unique_lex(exact_ci.entry(lower.clone()).or_default(), &arabic, score);

            let skel = phonetic_key(&lower);
            if !skel.is_empty() {
                push_unique_skel(skeleton.entry(skel).or_default(), &arabic, &lower, score);
            }
            let cons = consonant_key(&lower);
            if cons.len() >= 2 {
                push_unique_skel(consonants.entry(cons).or_default(), &arabic, &lower, score);
            }
        }
    }

    let mut bigrams: HashMap<(String, String), i32> = HashMap::new();
    for line in bi_src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let (Some(prev), Some(next), Some(boost_s)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let boost: i32 = boost_s.trim().parse().unwrap_or(20);
        bigrams
            .entry((prev.trim().to_owned(), next.trim().to_owned()))
            .and_modify(|b| {
                if boost > *b {
                    *b = boost;
                }
            })
            .or_insert(boost);
    }

    let prefixes: Vec<String> = [
        "el", "al", "ul", "wel", "wal", "bel", "bal", "fel", "fal", "lel", "lal", "kel", "kal",
        "w", "wa", "we", "b", "bi", "be", "f", "fi", "fe", "l", "li", "le", "k", "ka", "s", "sa",
        "ha", "7a", "ma", "la", "ya", "abdel", "3abdel", "abd", "3abd", "abou", "abo", "abu",
        "ibn", "ebn", "ben", "bin", "om", "um",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    let stats = EngineStats {
        lexicon_entries,
        variant_keys,
        bigram_pairs: bigrams.len(),
        loaded_from_disk,
    };

    EngineData {
        exact_ci,
        exact_cs,
        skeleton,
        consonants,
        bigrams,
        prefixes,
        stats,
    }
}

fn push_unique_lex(list: &mut Vec<LexEntry>, arabic: &str, score: i32) {
    if let Some(existing) = list.iter_mut().find(|e| e.arabic == arabic) {
        if score > existing.score {
            existing.score = score;
        }
    } else {
        list.push(LexEntry {
            arabic: arabic.to_owned(),
            score,
        });
    }
}

fn push_unique_skel(list: &mut Vec<SkeletonEntry>, arabic: &str, variant_norm: &str, score: i32) {
    if let Some(existing) = list.iter_mut().find(|e| e.arabic == arabic) {
        if score > existing.score {
            existing.score = score;
            existing.variant_norm = variant_norm.to_owned();
        }
    } else {
        list.push(SkeletonEntry {
            arabic: arabic.to_owned(),
            variant_norm: variant_norm.to_owned(),
            score,
        });
    }
}

fn validate(token: &str) -> Result<()> {
    if token.is_empty()
        || token.len() > crate::LIMIT
        || !token.is_ascii()
        || token.bytes().any(|c| c.is_ascii_control())
    {
        return Err(E_INVALIDARG.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_spellings_have_a_dictionary_first_choice() {
        let engine = Engine::connect().unwrap();
        for (key, entries) in &engine.data.exact_ci {
            if !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'\''))
            {
                continue;
            }
            let result = engine.query_with_context(key, None, 5).unwrap();
            assert!(
                entries
                    .iter()
                    .any(|entry| result.first() == Some(&entry.arabic)),
                "{key} {result:?}"
            );
        }
    }

    #[test]
    fn bounds() {
        for invalid in ["", "\0", "a\nb", "ع", &"a".repeat(257)] {
            assert!(validate(invalid).is_err())
        }
        assert!(validate(&"a".repeat(256)).is_ok());
    }

    #[test]
    fn egyptian_msa_and_variation_accuracy() {
        let engine = Engine::connect().unwrap();
        let cases = [
            ("ezayak", "إزيك"),
            ("ezzayak", "إزيك"),
            ("eZaYaK", "إزيك"),
            ("saba7", "صباح"),
            ("elkheir", "الخير"),
            ("el-kheir", "الخير"),
            ("3amel", "عامل"),
            ("eh", "إيه"),
            ("el7amdolellah", "الحمد لله"),
            ("inshallah", "إن شاء الله"),
            ("ISA", "إن شاء الله"),
            ("shokran", "شكرا"),
            ("7abibi", "حبيبي"),
            ("ma3lsh", "معلش"),
            ("delwa2ty", "دلوقتي"),
            ("kwayes", "كويس"),
            ("abdel-ra7man", "عبد الرحمن"),
            ("abou-treka", "أبو تريكة"),
            ("al-masry", "المصري"),
            ("felbeit", "فالبيت"),
            ("bel3arabi", "بالعربي"),
            ("7a2i2a", "حقيقة"),
            ("elgomhoureya", "الجمهورية"),
            ("almadrasa", "المدرسة"),
            ("maktaba", "مكتبة"),
            ("ezayak?", "إزيك؟"),
        ];
        for (input, expected) in cases {
            let got = engine.query(input).unwrap();
            assert!(
                got.first().map(String::as_str) == Some(expected),
                "expected '{expected}' first for '{input}', got {got:?}"
            );
        }
    }

    #[test]
    fn egyptian_chat_and_bare_words() {
        let engine = Engine::connect().unwrap();
        for (word, expected) in [
            ("salam", "سلام"),
            ("5eir", "خير"),
            ("mohem", "مهم"),
            ("shams", "شمس"),
            ("madrasa", "مدرسة"),
            ("ba7r", "بحر"),
            ("gom3a", "جمعة"),
            ("leil", "ليل"),
            ("3elm", "علم"),
            ("donya", "دنيا"),
            ("kas", "كاس"),
            ("sho8l", "شغل"),
            ("mosta7il", "مستحيل"),
            ("cinema", "سينما"),
            ("555", "خخخ"),
            ("7adretak", "حضرتك"),
            ("sad2ni", "صدقني"),
            ("ab2a", "أبقى"),
            ("mafrood", "مفروض"),
            ("botola", "بطولة"),
            ("subhanallah", "سبحان الله"),
            ("bismillah", "بسم الله"),
            ("el7", "الحمد لله"),
        ] {
            assert_eq!(engine.query(word).unwrap()[0], expected, "{word}");
        }
        for (word, unwanted) in [
            ("lessa", "لقصة"),
            ("yasta", "أسيوط"),
            ("zaki", "إزيك"),
            ("gool", "يوليو"),
        ] {
            assert!(
                !engine.query(word).unwrap().iter().any(|v| v == unwanted),
                "{word}"
            );
        }
        for (word, chat, formal) in [
            ("shokran", "شكرا", "شكراً"),
            ("tab3an", "طبعا", "طبعاً"),
            ("gedan", "جدا", "جداً"),
            ("fe3lan", "فعلا", "فعلاً"),
            ("aslan", "أصلا", "أصلاً"),
            ("dayman", "دايما", "دايماً"),
            ("ahlan", "أهلا", "أهلاً"),
        ] {
            let choices = engine.query(word).unwrap();
            assert_eq!(choices[0], chat);
            assert!(choices.iter().any(|v| v == formal));
        }
    }

    #[test]
    fn context_aware_bigram_boosts_expected_next_word() {
        let engine = Engine::connect().unwrap();
        let after_sabah = engine
            .query_with_context("el5eir", Some("صباح"), 5)
            .unwrap();
        assert_eq!(after_sabah.first().map(String::as_str), Some("الخير"));

        let after_3amel = engine.query_with_context("eh", Some("عامل"), 5).unwrap();
        assert_eq!(after_3amel.first().map(String::as_str), Some("إيه"));

        let after_salam = engine
            .query_with_context("3aleikom", Some("السلام"), 5)
            .unwrap();
        assert_eq!(after_salam.first().map(String::as_str), Some("عليكم"));
    }

    #[test]
    fn morphological_and_oov_transliteration_always_returns_arabic() {
        let engine = Engine::connect().unwrap();
        // Morphological prefix + stem
        let welketab = engine.query("welketab").unwrap();
        assert!(
            welketab.iter().any(|c| c == "والكتاب"),
            "expected والكتاب in {welketab:?}"
        );
        // Out-of-vocabulary proper noun / unseen Arabizi still produces Arabic via beam transducer
        let oov = engine.query("moustafa99").unwrap();
        assert!(!oov.is_empty());
        assert!(
            oov[0]
                .chars()
                .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
        );
    }
}
