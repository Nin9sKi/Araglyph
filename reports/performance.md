# Engine Performance

The offline benchmark uses the 160 inputs in [the test corpus](../tests/corpus.txt) against Araglyph 0.4.3's built-in dictionary of **1,979 entries**, **6,342 spelling variants**, **378 context pairs**, and **142,798 Arabic frequency entries** (with prefix-guided dictionary beam search).

| Araglyph 0.4.3 offline engine | Startup | Median (p50) | 95th percentile (p95) | Empty results |
| --- | ---: | ---: | ---: | ---: |
| x64 (`x86_64-pc-windows-gnullvm`) | 12.17 ms | 46 µs | 203 µs | 0 |
| x86 (`i686-pc-windows-gnullvm`) | 11.71 ms | 58 µs | 237 µs | 0 |

Both architectures returned **1,110 candidates** across all 160 queries with **0 empty results**. The benchmark measures pure offline engine latency; Windows TSF routing, candidate popup rendering, and host application latency are outside its scope.

## Optional Local AI Worker (Qwen3-4B Q4_K_M, CPU)

When the optional Language Pack is installed and **Typing → AI suggestions** is enabled, the persistent local helper (`araglyph-helper.exe ai-worker`) loads the model once in memory and scores candidate menus using conditional log-probability with KV prefix caching:

- **One-time warm-up:** ~2.84 s (12-thread x64 CPU)
- **Warm contextual ranking (6 verified Arabic examples):** **311 ms – 560 ms** per paused word, with zero blocking on keystrokes and automatic cancellation if the user continues typing, navigates, or hovers.

Timings vary by CPU, load, and power profile. Run `araglyph-check.exe` from a local build to measure engine latency on your own hardware.
