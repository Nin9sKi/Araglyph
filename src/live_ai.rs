//! One local, cancellable ranking request per idle composition.
//! An answer is only an index into the original menu, never arbitrary text.
//! Uses the persistent local `ai-worker` (`llama.dll`) for ~0.3-0.6s warm responses,
//! with zero network access and zero keystroke blocking.

use crate::{ai_worker, config, maintenance, tsf::InferenceGuard};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
};

pub struct Review {
    pub result: Receiver<Vec<String>>,
    stop: Arc<AtomicBool>,
}

impl Drop for Review {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

fn is_arabic_candidate(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 160
        && s.chars()
            .any(|c| matches!(c, '\u{0621}'..='\u{064a}'))
        && s.chars()
            .all(|c| matches!(c, 'ء'..='ي' | '\u{064b}'..='\u{0652}' | ' '))
}

/// Applies an AI 1-based pick among `rank_slots` while leaving any non-Arabic slots
/// (such as an emoji at index 1) untouched in place.
fn apply_pick(mut items: Vec<String>, rank_slots: &[usize], pick: usize) -> Option<Vec<String>> {
    if !(1..=rank_slots.len()).contains(&pick) {
        return None;
    }
    if pick == 1 {
        return Some(items);
    }
    let chosen_slot = rank_slots[pick - 1];
    let chosen = items[chosen_slot].clone();
    for k in (1..pick).rev() {
        let dst = rank_slots[k];
        let src = rank_slots[k - 1];
        items[dst] = items[src].clone();
    }
    items[rank_slots[0]] = chosen;
    Some(items)
}

pub fn start(raw: String, history: String, items: Vec<String>) -> Option<Review> {
    if items.len() < 2
        || items.len() > 9
        || raw.len() > 64
        || raw.contains("<|")
        || history.contains("<|")
        || history.len() > 256
        || !is_arabic_candidate(&items[0])
    {
        return None;
    }
    let arabic_slots: Vec<usize> = items
        .iter()
        .enumerate()
        .filter_map(|(i, s)| is_arabic_candidate(s).then_some(i))
        .collect();
    if arabic_slots.len() < 2 {
        return None;
    }

    let (tx, result) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let cancel = stop.clone();
    let guard = InferenceGuard::acquire();
    std::thread::Builder::new()
        .name("Araglyph local ranking".into())
        .spawn(move || {
            let _hold = guard;
            let stopped = || cancel.load(Ordering::Acquire) || !config::enabled("AiSuggestions");
            if stopped() || !crate::vocabulary::personalize(&raw, Vec::new()).is_empty() {
                return;
            }
            let Ok(root) = maintenance::install_dir() else {
                return;
            };
            let dir = root.join("LanguagePack");
            if !ai_worker::pack_ready(&dir) {
                return;
            }
            let Ok(engine) = crate::Engine::connect() else {
                return;
            };
            // Never replace an explicitly protected first choice (exact unambiguous words,
            // stretched chat words, laughter, or direct bigram matches).
            let protect = engine.protect_first(&raw, &items[0], &history);
            let rank_slots = if protect {
                &arabic_slots[1..]
            } else {
                &arabic_slots[..]
            };
            if rank_slots.len() < 2 {
                return;
            }
            let candidates: Vec<String> = rank_slots
                .iter()
                .take(5)
                .map(|&idx| items[idx].clone())
                .collect();
            let used_slots = &rank_slots[..candidates.len()];
            if let Some(pick) = ai_worker::rank_via_worker(&raw, &history, &candidates, &stopped)
                && !stopped()
                && let Some(ranked) = apply_pick(items, used_slots, pick)
            {
                let _ = tx.send(ranked);
            }
        })
        .ok()?;
    Some(Review { result, stop })
}

/// Runs the same fast warm-worker ranking for the Settings live preview box.
pub fn rank_preview(raw: &str, history: &str, items: Vec<String>) -> Option<Vec<String>> {
    if !config::enabled("AiSuggestions")
        || items.len() < 2
        || raw.len() < 3
        || raw.len() > 64
        || !is_arabic_candidate(&items[0])
    {
        return None;
    }
    let arabic_slots: Vec<usize> = items
        .iter()
        .enumerate()
        .filter_map(|(i, s)| is_arabic_candidate(s).then_some(i))
        .collect();
    if arabic_slots.len() < 2 {
        return None;
    }
    let engine = crate::Engine::connect().ok()?;
    let protect = engine.protect_first(raw, &items[0], history);
    let rank_slots = if protect {
        &arabic_slots[1..]
    } else {
        &arabic_slots[..]
    };
    if rank_slots.len() < 2 {
        return None;
    }
    let candidates: Vec<String> = rank_slots
        .iter()
        .take(5)
        .map(|&idx| items[idx].clone())
        .collect();
    let used_slots = &rank_slots[..candidates.len()];
    let pick = ai_worker::rank_via_worker(raw, history, &candidates, &|| {
        !config::enabled("AiSuggestions")
    })?;
    apply_pick(items, used_slots, pick)
}

#[cfg(test)]
fn rank_cli_fallback(
    dir: &std::path::Path,
    raw: &str,
    history: &str,
    mut items: Vec<String>,
    first: usize,
    stop: impl Fn() -> bool,
) -> Option<Vec<String>> {
    if items.len() < first + 2 {
        return None;
    }
    let choices = items[first..]
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if history.is_empty() {
                format!("{}: {s}", i + 1)
            } else {
                format!("{}: {history} {s}", i + 1)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let query = if history.is_empty() {
        raw.to_owned()
    } else {
        format!("{history} {raw}")
    };
    let prompt = format!(
        "<|im_start|>system\nاختر العبارة العربية الصحيحة والأكثر طبيعية. أجب برقم الاختيار فقط.<|im_end|>\n<|im_start|>user\n{query}\n{choices}\nما رقم العبارة الصحيحة؟<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"
    );
    let grammar = format!("root ::= [1-{}]\n", items.len() - first);
    let reply = crate::inference::complete(dir, prompt, Some(grammar), true, stop).ok()?;
    let n = reply.parse::<usize>().ok()?;
    if !(1..=items.len() - first).contains(&n) {
        return None;
    }
    items[first..first + n].rotate_right(1);
    Some(items)
}

#[test]
#[ignore = "requires local Language Pack"]
fn real_ranking() {
    let dir = std::path::Path::new("target/language-pack")
        .canonicalize()
        .unwrap();
    let options = vec!["العلم".to_owned(), "العالم".to_owned(), "العلمى".to_owned()];
    let answer = rank_cli_fallback(&dir, "el3alam", "كأس", options, 0, || false).unwrap();
    assert_eq!(answer[0], "العالم");
    let pinned = rank_cli_fallback(&dir, "el3alam", "كأس", answer.clone(), 1, || false).unwrap();
    assert_eq!(pinned[0], answer[0]);
    assert!(rank_cli_fallback(&dir, "el3alam", "كأس", answer, 0, || true).is_none());
}

#[test]
fn safe_first_choices() {
    let e = crate::Engine::connect().unwrap();
    for key in [
        "wokala2",
        "almamlokah",
        "alsha5syah",
        "yastaaaaaaaaaaaaaa",
        "hahahahaha",
    ] {
        let first = e.query(key).unwrap().remove(0);
        assert!(e.protect_first(key, &first, "سياق"), "should protect {key}");
    }
    // Ambiguous dictionary words must remain open to contextual AI ranking.
    for key in ["el3alam", "elgama3a", "el7al", "3alam"] {
        let first = e.query(key).unwrap().remove(0);
        assert!(
            !e.protect_first(key, &first, "سياق"),
            "should allow AI context ranking for {key}"
        );
    }
    // English-promoted menus skip AI review; emoji at slot 1 stays pinned in place.
    assert!(
        start(
            "test".into(),
            String::new(),
            vec!["English".into(), "تست".into()]
        )
        .is_none()
    );
    let with_emoji = vec!["العلم".into(), "🌍".into(), "العالم".into()];
    let updated = apply_pick(with_emoji, &[0, 2], 2).unwrap();
    assert_eq!(updated, vec!["العالم", "🌍", "العلم"]);
}
