# Engine Performance

The offline benchmark uses the 160 inputs in [the test corpus](../tests/corpus.txt) against Araglyph 0.3.0's built-in dictionary of **1,837 entries**, **5,844 spelling variants**, and **335 context pairs**.

| Araglyph 0.3.0 engine | Startup | Median (p50) | 95th percentile (p95) | Maximum | Empty results |
| --- | ---: | ---: | ---: | ---: | ---: |
| x64 (`x86_64-pc-windows-gnullvm`) | 10.56 ms | 12 µs | 66 µs | 171 µs | 0 |
| x86 (`i686-pc-windows-gnullvm`) | 13.04 ms | 20 µs | 157 µs | 850 µs | 0 |

Both architectures returned **969 candidates** across all 160 queries with **0 empty results**. The benchmark measures pure offline engine latency; Windows TSF routing, candidate popup rendering, and host application latency are outside its scope.

Timings vary by CPU, load, and power profile. Run `araglyph-check.exe` from a local build to measure engine latency on your own hardware.
