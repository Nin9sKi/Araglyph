//! User-owned data and safe local/portable backups.
//! TSV fields cannot contain line breaks, tabs or directional/control characters.

use crate::config::{self, FEATURES, OPTIONS};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{Foundation::*, Storage::FileSystem::*},
    core::*,
};

pub type Words = BTreeMap<(char, String), String>;
pub const HEADER_V2: &str = "Araglyph\t2";
pub const HEADER_V1_ARAGLYPH: &str = "Araglyph\t1";
pub const HEADER_V1_LEGACY: &str = "7arf\t1";

fn data_dir() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(E_FAIL)?)
            .join("Araglyph"),
    )
}

fn legacy_data_dir() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(E_FAIL)?).join("7arf"))
}

pub fn path() -> Result<PathBuf> {
    Ok(data_dir()?.join("vocabulary.tsv"))
}

pub fn auto_backup_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("auto-backup.araglyph"))
}

pub fn read() -> Result<Words> {
    let p = path()?;
    if p.try_exists()? {
        return parse_words(&limited(&p)?);
    }
    // Seamless read fallback if legacy 7arf vocabulary exists prior to migration.
    let legacy = legacy_data_dir()?.join("vocabulary.tsv");
    if legacy.try_exists()? {
        return parse_words(&limited(&legacy)?);
    }
    Ok(Words::new())
}

pub fn limited(p: &Path) -> Result<String> {
    if fs::metadata(p)?.len() > 2_097_152 {
        return Err(E_INVALIDARG.into());
    }
    Ok(fs::read_to_string(p)?)
}

pub fn parse_words(s: &str) -> Result<Words> {
    let mut words = Words::new();
    for row in s.lines() {
        if row.is_empty() {
            continue;
        }
        let mut fields = row.split('\t');
        let (Some(kind), Some(key), Some(val), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(E_INVALIDARG.into());
        };
        let max_len = if kind == "S" { 200 } else { 96 };
        if !matches!(kind, "D" | "L" | "S")
            || key.is_empty()
            || key.len() > 64
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'\''))
            || val.trim().is_empty()
            || val.chars().count() > max_len
            || val.chars().any(|c| {
                c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            || words.len() >= 10000
            || words
                .insert(
                    (kind.as_bytes()[0] as char, key.to_ascii_lowercase()),
                    val.to_owned(),
                )
                .is_some()
        {
            return Err(Error::new(
                E_INVALIDARG,
                "Invalid or duplicate vocabulary entry",
            ));
        }
    }
    Ok(words)
}

pub fn format_words(words: &Words) -> String {
    words
        .iter()
        .map(|((kind, key), value)| format!("{kind}\t{key}\t{value}\n"))
        .collect()
}

pub fn write(words: &Words) -> Result<()> {
    let p = path()?;
    fs::create_dir_all(p.parent().ok_or(E_FAIL)?)?;
    let data = format_words(words);
    if data.len() > 2_000_000 || parse_words(&data)? != *words {
        return Err(E_INVALIDARG.into());
    }
    if config::enabled("AutoBackup") {
        snapshot(&p, &data)?;
        let _ = write_auto_backup_from_current();
    }
    replace(&p, &data)
}

fn write_raw(words: &Words) -> Result<()> {
    let p = path()?;
    fs::create_dir_all(p.parent().ok_or(E_FAIL)?)?;
    let data = format_words(words);
    if data.len() > 2_000_000 || parse_words(&data)? != *words {
        return Err(E_INVALIDARG.into());
    }
    replace(&p, &data)
}

fn snapshot(p: &Path, next: &str) -> Result<()> {
    let backup = p.with_extension("previous.tsv");
    if p.try_exists()? {
        let previous = limited(p)?;
        let valid = parse_words(&previous)?;
        if previous == next {
            if !backup.try_exists()? && !valid.is_empty() {
                replace(&backup, &previous)?;
            }
            return Ok(());
        }
        if !valid.is_empty() {
            return replace(&backup, &previous);
        }
    }
    if !next.is_empty() && !backup.try_exists()? {
        replace(&backup, next)?;
    }
    Ok(())
}

/// Captures an atomic local backup of both preferences and vocabulary whenever
/// `AutoBackup` is enabled.
pub fn maybe_auto_backup() -> Result<()> {
    if !config::enabled("AutoBackup") {
        return Ok(());
    }
    write_auto_backup_from_current()
}

fn write_auto_backup_from_current() -> Result<()> {
    let target = auto_backup_path()?;
    fs::create_dir_all(target.parent().ok_or(E_FAIL)?)?;
    let payload = backup()?;
    let _ = decode(&payload)?;
    replace(&target, &payload)
}

/// Returns true if a valid local automatic backup (full preferences + vocabulary
/// or previous vocabulary snapshot) is ready to restore.
pub fn has_local_backup() -> bool {
    if let Ok(full) = auto_backup_path()
        && full.is_file()
        && limited(&full).and_then(|d| decode(&d)).is_ok()
    {
        return true;
    }
    if let Ok(p) = path() {
        let prev = p.with_extension("previous.tsv");
        if prev.is_file()
            && limited(&prev)
                .and_then(|d| parse_words(&d))
                .is_ok_and(|w| !w.is_empty())
        {
            return true;
        }
    }
    false
}

/// Short human-readable status of the local automatic backup for the UI.
pub fn local_backup_summary() -> Option<String> {
    if let Ok(full) = auto_backup_path()
        && full.is_file()
        && let Ok(raw) = limited(&full)
        && let Ok(parsed) = decode(&raw)
    {
        let words = parsed.words.keys().filter(|(k, _)| *k == 'D').count();
        let shortcuts = parsed.words.keys().filter(|(k, _)| *k == 'S').count();
        let learned = parsed.words.keys().filter(|(k, _)| *k == 'L').count();
        return Some(format!(
            "Local snapshot ready ({words} words, {shortcuts} shortcuts, {learned} learned + preferences)"
        ));
    }
    if let Ok(p) = path() {
        let prev = p.with_extension("previous.tsv");
        if prev.is_file()
            && let Ok(raw) = limited(&prev)
            && let Ok(w) = parse_words(&raw)
            && !w.is_empty()
        {
            return Some(format!(
                "Previous vocabulary copy ready ({} entries)",
                w.len()
            ));
        }
    }
    None
}

/// Safely restores the automatic local backup (preferences + vocabulary, or
/// falls back to the previous vocabulary snapshot). Rolls back atomically on error.
pub fn restore_previous() -> Result<()> {
    if let Ok(full) = auto_backup_path()
        && full.try_exists()?
    {
        let data = limited(&full)?;
        return restore(&data);
    }
    restore_file(&path()?)
}

fn restore_file(p: &Path) -> Result<()> {
    let data = limited(&p.with_extension("previous.tsv"))?;
    if parse_words(&data)?.is_empty() {
        return Err(E_INVALIDARG.into());
    }
    replace(p, &data)
}

pub fn editor_entry(key: &str, text: &str) -> String {
    match key.strip_prefix('/') {
        Some(shortcut) => format!("S\t{shortcut}\t{text}\n"),
        None => format!("D\t{key}\t{text}\n"),
    }
}

pub fn replace(p: &Path, data: &str) -> Result<()> {
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = p.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos())
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = (|| {
        file.write_all(data.as_bytes())?;
        file.sync_all()?;
        drop(file);
        unsafe {
            MoveFileExW(
                &HSTRING::from(temp.as_os_str()),
                &HSTRING::from(p.as_os_str()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        }
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub fn personalize(token: &str, mut values: Vec<String>) -> Vec<String> {
    let personal = config::enabled("Personal");
    let phrases = config::enabled("Phrases");
    if (personal || phrases)
        && let Ok(words) = read()
    {
        if let Some(v) = preference(&words, token, personal, phrases) {
            values.retain(|s| s != v);
            values.insert(0, v.clone());
        }
    }
    values
}

fn preference<'a>(
    words: &'a Words,
    token: &str,
    personal: bool,
    phrases: bool,
) -> Option<&'a String> {
    let key = token.to_ascii_lowercase();
    if phrases && let Some(value) = words.get(&('S', key.clone())) {
        return Some(value);
    }
    if personal {
        return words
            .get(&('D', key.clone()))
            .or_else(|| words.get(&('L', key)));
    }
    None
}

/// Safely copies legacy `%LOCALAPPDATA%\7arf` vocabulary files into `%LOCALAPPDATA%\Araglyph`.
/// Never overwrites existing Araglyph vocabulary files.
pub fn migrate_from_legacy() -> Result<usize> {
    let legacy = legacy_data_dir()?;
    if !legacy.is_dir() {
        return Ok(0);
    }
    let target = data_dir()?;
    fs::create_dir_all(&target)?;
    let mut copied = 0usize;
    for name in ["vocabulary.tsv", "vocabulary.previous.tsv"] {
        let src = legacy.join(name);
        let dst = target.join(name);
        if src.is_file() && !dst.try_exists()? {
            let content = limited(&src)?;
            if parse_words(&content).is_ok() {
                replace(&dst, &content)?;
                copied += 1;
            }
        }
    }
    Ok(copied)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExtendedPrefs {
    candidate_count: u32,
    arabic_punctuation: bool,
    mica_backdrop: bool,
    features: Vec<(String, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DecodedBackup {
    values: Vec<u32>,
    extended: Option<ExtendedPrefs>,
    words: Words,
}

pub fn backup() -> Result<String> {
    let mut output = format!("{HEADER_V2}\n");
    for &(name, default, _, _) in OPTIONS {
        output.push_str(&format!("{name}\t{}\n", config::number(name, default)));
    }
    output.push_str("EXTENDED\n");
    output.push_str(&format!("CandidateCount\t{}\n", config::candidate_count()));
    output.push_str(&format!(
        "ArabicPunctuation\t{}\n",
        u32::from(config::arabic_punctuation())
    ));
    output.push_str(&format!(
        "MicaBackdrop\t{}\n",
        u32::from(config::mica_backdrop())
    ));
    for &(name, _, _) in FEATURES {
        output.push_str(&format!("{name}\t{}\n", u32::from(config::enabled(name))));
    }
    output.push_str("WORDS\n");
    output.push_str(&format_words(&read()?));
    Ok(output)
}

fn decode(data: &str) -> Result<DecodedBackup> {
    let (head_section, words_section) = data.split_once("\nWORDS\n").ok_or(E_INVALIDARG)?;
    let (settings_part, ext_part) = match head_section.split_once("\nEXTENDED\n") {
        Some((s, e)) => (s, Some(e)),
        None => (head_section, None),
    };
    let mut lines = settings_part.lines();
    let header = lines.next().ok_or(E_INVALIDARG)?;
    let is_v2 = header == HEADER_V2;
    if !is_v2 && header != HEADER_V1_ARAGLYPH && header != HEADER_V1_LEGACY {
        return Err(E_INVALIDARG.into());
    }
    if is_v2 != ext_part.is_some() {
        return Err(E_INVALIDARG.into());
    }

    let mut values = Vec::with_capacity(OPTIONS.len());
    for &(name, _, min, max) in OPTIONS {
        let (key, raw) = lines
            .next()
            .and_then(|s| s.split_once('\t'))
            .ok_or(E_INVALIDARG)?;
        let n = raw.parse::<u32>().map_err(|_| E_INVALIDARG)?;
        if key != name || n < min || n > max {
            return Err(E_INVALIDARG.into());
        }
        if key.ends_with("Key")
            && OPTIONS
                .iter()
                .zip(&values)
                .any(|((other, _, _, _), previous)| other.ends_with("Key") && *previous == n)
        {
            return Err(Error::new(E_INVALIDARG, "Duplicate shortcut"));
        }
        values.push(n);
    }
    if lines.next().is_some() {
        return Err(E_INVALIDARG.into());
    }

    let extended = if let Some(ext) = ext_part {
        let mut candidate_count = 5u32;
        let mut arabic_punctuation = true;
        let mut mica_backdrop = true;
        let mut features = Vec::new();
        for line in ext.lines() {
            if line.is_empty() {
                continue;
            }
            let (key, raw) = line.split_once('\t').ok_or(E_INVALIDARG)?;
            let n = raw.parse::<u32>().map_err(|_| E_INVALIDARG)?;
            match key {
                "CandidateCount" if (3..=9).contains(&n) => candidate_count = n,
                "ArabicPunctuation" if n <= 1 => arabic_punctuation = n != 0,
                "MicaBackdrop" if n <= 1 => mica_backdrop = n != 0,
                other if n <= 1 && FEATURES.iter().any(|row| row.0 == other) => {
                    if features.iter().any(|(k, _)| k == other) {
                        return Err(E_INVALIDARG.into());
                    }
                    features.push((other.to_owned(), n));
                }
                _ => return Err(E_INVALIDARG.into()),
            }
        }
        Some(ExtendedPrefs {
            candidate_count,
            arabic_punctuation,
            mica_backdrop,
            features,
        })
    } else {
        None
    };

    Ok(DecodedBackup {
        values,
        extended,
        words: parse_words(words_section)?,
    })
}

pub fn restore(data: &str) -> Result<()> {
    fn apply(decoded: &DecodedBackup) -> Result<()> {
        for (&(name, _, _, _), n) in OPTIONS.iter().zip(&decoded.values) {
            config::set_raw(name, *n)?;
        }
        if let Some(ext) = &decoded.extended {
            config::set_candidate_count_raw(ext.candidate_count)?;
            config::set_arabic_punctuation_raw(ext.arabic_punctuation)?;
            config::set_mica_backdrop_raw(ext.mica_backdrop)?;
            for (name, val) in &ext.features {
                config::set_raw(name, *val)?;
            }
        }
        write_raw(&decoded.words)
    }
    let next = decode(data)?;
    let previous = decode(&backup()?)?;
    if let Err(error) = apply(&next) {
        let _ = apply(&previous);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_independent_and_roundtrip() {
        let text = editor_entry("/brb", "راجع حالاً")
            + &editor_entry("brb", "برب")
            + &editor_entry(
                "/salamfull",
                "السلام عليكم ورحمة الله وبركاته، أتمنى أن تكون بخير",
            );
        let words = parse_words(&text).unwrap();
        assert_eq!(parse_words(&format_words(&words)).unwrap(), words);
        assert_eq!(preference(&words, "BRB", false, true).unwrap(), "راجع حالاً");
        assert_eq!(preference(&words, "brb", true, false).unwrap(), "برب");
        assert!(preference(&words, "BRB", false, false).is_none());
    }

    #[test]
    fn snapshot_recovers_previous_valid_words() {
        let root = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join(format!(
                "araglyph-words-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir(&root).unwrap();
        let p = root.join("dictionary.tsv");
        let old = editor_entry("ezayak", "إزيك");
        let new = editor_entry("/brb", "راجع حالاً");
        snapshot(&p, &old).unwrap();
        replace(&p, &old).unwrap();
        snapshot(&p, &new).unwrap();
        replace(&p, &new).unwrap();
        snapshot(&p, &new).unwrap();
        restore_file(&p).unwrap();
        assert_eq!(limited(&p).unwrap(), old);
        replace(&p, "broken").unwrap();
        assert!(snapshot(&p, &new).is_err());
        restore_file(&p).unwrap();
        assert_eq!(limited(&p).unwrap(), old);
        fs::remove_file(p.with_extension("previous.tsv")).unwrap();
        fs::remove_file(p).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn validate_backup_v2_and_legacy_v1() {
        // Legacy 7arf v1 backup must still decode cleanly!
        let mut legacy = format!("{HEADER_V1_LEGACY}\n");
        for &(key, v, _, _) in OPTIONS {
            legacy.push_str(&format!("{key}\t{v}\n"));
        }
        legacy.push_str("WORDS\nD\t7abibi\tحبيبي\nL\t3ayez\tعايز\n");
        let dec = decode(&legacy).unwrap();
        assert_eq!(dec.values.len(), OPTIONS.len());
        assert!(dec.extended.is_none());
        assert_eq!(
            format_words(&dec.words),
            legacy.split_once("WORDS\n").unwrap().1
        );

        // Full Araglyph v2 backup with extended preferences & shortcuts
        let mut v2 = format!("{HEADER_V2}\n");
        for &(key, v, _, _) in OPTIONS {
            v2.push_str(&format!("{key}\t{v}\n"));
        }
        v2.push_str("EXTENDED\nCandidateCount\t7\nArabicPunctuation\t0\nMicaBackdrop\t1\n");
        for &(feat, _, _) in FEATURES {
            v2.push_str(&format!("{feat}\t1\n"));
        }
        v2.push_str("WORDS\nD\t7abibi\tحبيبي\nS\tbrb\tراجع حالاً\n");
        let dec2 = decode(&v2).unwrap();
        let ext = dec2.extended.unwrap();
        assert_eq!(ext.candidate_count, 7);
        assert!(!ext.arabic_punctuation);
        assert_eq!(ext.features.len(), FEATURES.len());

        for bad in [
            legacy.replace("Theme\t0", "Theme\t8"),
            legacy.replace("WORDS", "EXTRA"),
            legacy.replace("3ayez", "..\\path"),
            legacy + "D\t7abibi\tx\n",
            v2.replace("CandidateCount\t7", "CandidateCount\t99"),
        ] {
            assert!(decode(&bad).is_err());
        }
    }
}
