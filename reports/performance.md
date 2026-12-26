# Performance Report — 7arf 0.2.0 (Standalone Rust Engine + GPUI)

Measured on Windows 11 x64 build 26300 (125% display scaling), release `0.2.0`.

## Standalone Rust Transliteration Engine (`7arf-check.exe`)
160-query corpus (`tests/corpus.txt`), 1,553 lexicon stems, 5,119 spelling variants, 335 context bigram pairs, 100% in-process & offline (zero COM IPC, zero external processes):

| Architecture | Engine Init | Queries | Candidates | Empty | p50 | p95 | Max |
|---|---:|---:|---:|---:|---:|---:|---:|
| x64 (`x86_64`) | 8.19 ms | 160 | 1,008 | 0 | **10 µs** | **44 µs** | **110 µs** |
| x86 (`i686`) | 9.14 ms | 160 | 1,008 | 0 | **15 µs** | **63 µs** | **137 µs** |

*(For reference, the legacy `0.1.x` external COM bridge measured `p50 = 266 µs`, `p95 = 11,331 µs`, `max = 114,341 µs` on x64. The standalone Rust engine is **~26× faster at median** and **~1,000× faster at worst-case latency** while eliminating the external server process completely.)*

## Desktop Application (`7arf.exe` — GPUI 0.3.0 / Direct3D 11 + Mica)
- **Release artifact sizes (`dist/`):**
  - `7arf-Setup-0.2.0.exe`: `9,022,594` bytes (complete self-contained offline installer including 32/64-bit TSF DLLs, GPUI app, helper probes, and `data/` linguistic files)
  - `7arf.exe`: `30,542,336` bytes (GPUI Direct3D 11 renderer, GPUI Component, 96 Lucide SVGs, built-in engine)
  - `sevenarf64-020.dll`: `1,294,848` bytes (lean native Win32/GDI+/DWM + built-in Rust engine — zero GPUI linked)
  - `sevenarf32-020.dll`: `1,465,344` bytes (lean 32-bit native Win32/GDI+/DWM + built-in Rust engine)
  - `data/lexicon.tsv`: `55,409` bytes · `data/bigrams.tsv`: `6,827` bytes
- **`--smoke` (cold start + all 6 pages rendered via D3D11 + clean exit):** `2,029 ms`
- **3-second idle sample (GPUI window open at 125% DPI with Mica active, indicator off):** `46.88 ms` CPU delta, `86,315,008` private bytes (~82.3 MB), `71,344,128` working-set bytes (~68.0 MB).
- The TSF worker channel bounds lookup latency to 25 ms and fails open to original Latin text on saturation.
