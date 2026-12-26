use araglyph::Engine;
use std::{process::ExitCode, time::Instant};

fn check() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--eval")
        && let Some(path) = args.get(1)
    {
        let engine = Engine::connect()?;
        let content = std::fs::read_to_string(path)?;
        for line in content.lines() {
            let tok = line.trim();
            if tok.is_empty() {
                continue;
            }
            let cands = engine.query_with_context(tok, None, 10).unwrap_or_default();
            println!("{tok}\t{}", cands.join("|"));
        }
        return Ok(());
    }
    let start = Instant::now();
    let engine = Engine::connect()?;
    let init = start.elapsed();
    let stats = engine.stats();
    println!(
        "Araglyph standalone Rust engine ready in {:.2?} ({} entries, {} variants, {} context pairs, disk={})",
        init,
        stats.lexicon_entries,
        stats.variant_keys,
        stats.bigram_pairs,
        stats.loaded_from_disk
    );

    let mut times = Vec::new();
    let mut total_candidates = 0usize;
    let mut empty = 0usize;
    let mut prev: Option<String> = None;

    for token in include_str!("../tests/corpus.txt").lines() {
        let t = Instant::now();
        let got = engine.query_with_context(token, prev.as_deref(), 9)?;
        times.push(t.elapsed().as_micros());
        total_candidates += got.len();
        if got.is_empty() {
            empty += 1;
            prev = None;
        } else {
            prev = got.first().cloned();
        }
    }

    times.sort_unstable();
    let n = times.len();
    println!(
        "{n} queries, {total_candidates} candidates, {empty} empty. Query us p50={} p95={} max={}",
        times[n / 2],
        times[n * 95 / 100],
        times[n - 1]
    );
    if total_candidates == 0 {
        return Err("Engine returned zero candidates".into());
    }
    let smoke = engine.query("ezayak")?;
    if smoke.first().map(String::as_str) != Some("إزيك") {
        return Err(format!("Unexpected smoke result for ezayak: {smoke:?}").into());
    }
    Ok(())
}

fn main() -> ExitCode {
    match check() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Araglyph check failed: {e}");
            ExitCode::FAILURE
        }
    }
}
