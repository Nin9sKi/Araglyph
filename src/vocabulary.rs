//! User-owned data. TSV fields cannot contain line breaks, tabs or controls.
use crate::config::{self, OPTIONS};
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf};
use windows::{
    Win32::{Foundation::*, Storage::FileSystem::*},
    core::*,
};
pub type Words = BTreeMap<(char, String), String>;
pub const HEADER: &str = "7arf\t1";
pub fn path() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(E_FAIL)?)
            .join("7arf")
            .join("vocabulary.tsv"),
    )
}
pub fn read() -> Result<Words> {
    let p = path()?;
    if !p.try_exists()? {
        return Ok(Words::new());
    }
    parse_words(&limited(&p)?)
}
pub fn limited(p: &std::path::Path) -> Result<String> {
    if fs::metadata(p)?.len() > 2_097_152 {
        return Err(E_INVALIDARG.into());
    }
    Ok(fs::read_to_string(p)?)
}
pub fn parse_words(s: &str) -> Result<Words> {
    let mut words = Words::new();
    for row in s.lines() {
        let mut fields = row.split('\t');
        let (Some(kind), Some(key), Some(val), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(E_INVALIDARG.into());
        };
        if !matches!(kind, "D" | "L")
            || key.is_empty()
            || key.len() > 64
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'\''))
            || val.trim().is_empty()
            || val.chars().count() > 96
            || val.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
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
    replace(&p, &data)
}
pub fn replace(p: &std::path::Path, data: &str) -> Result<()> {
    let temp = p.with_extension(format!("{}.tmp", std::process::id()));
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
    if config::number("Personal", 0) == 0 {
        return values;
    }
    if let Ok(words) = read() {
        let key = token.to_ascii_lowercase();
        let preferred = words
            .get(&('D', key.clone()))
            .or_else(|| words.get(&('L', key)));
        if let Some(v) = preferred {
            values.retain(|s| s != v);
            values.insert(0, v.clone());
        }
    }
    values
}
pub fn backup() -> Result<String> {
    let mut output = format!("{HEADER}\n");
    for &(name, default, _, _) in OPTIONS {
        output.push_str(&format!("{name}\t{}\n", config::number(name, default)))
    }
    output.push_str("WORDS\n");
    output.push_str(&format_words(&read()?));
    Ok(output)
}
fn decode(data: &str) -> Result<(Vec<u32>, Words)> {
    let (settings, words) = data.split_once("\nWORDS\n").ok_or(E_INVALIDARG)?;
    let mut lines = settings.lines();
    if lines.next() != Some(HEADER) {
        return Err(E_INVALIDARG.into());
    }
    let mut values = vec![];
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
    Ok((values, parse_words(words)?))
}
pub fn restore(data: &str) -> Result<()> {
    fn apply(values: &[u32], words: &Words) -> Result<()> {
        for (&(name, _, _, _), n) in OPTIONS.iter().zip(values) {
            config::set(name, *n)?;
        }
        write(words)
    }
    let (values, words) = decode(data)?;
    let (old, previous) = decode(&backup()?)?;
    if let Err(error) = apply(&values, &words) {
        apply(&old, &previous)?;
        return Err(error);
    }
    Ok(())
}
#[test]
fn validate_backup() {
    let mut s = format!("{HEADER}\n");
    for &(key, v, _, _) in OPTIONS {
        s.push_str(&format!("{key}\t{v}\n"))
    }
    s.push_str("WORDS\nD\t7abibi\tحبيبي\nL\t3ayez\tعايز\n");
    let (v, words) = decode(&s).unwrap();
    assert_eq!(v.len(), OPTIONS.len());
    assert_eq!(format_words(&words), s.split_once("WORDS\n").unwrap().1);
    for bad in [
        s.replace("Theme\t0", "Theme\t8"),
        s.replace("WORDS", "EXTRA"),
        s.replace("3ayez", "..\u{5c}path"),
        s + "D\t7abibi\tx\n",
    ] {
        assert!(decode(&bad).is_err());
    }
}
