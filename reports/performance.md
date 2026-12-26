# Engine performance

The offline benchmark uses the 160 inputs in [the test corpus](../tests/corpus.txt). The expanded engine contains 1,837 dictionary entries, 5,844 spellings and 335 context pairs.

| 0.2.0 engine | Startup | Median | 95th percentile | Maximum | Empty results |
| --- | ---: | ---: | ---: | ---: | ---: |
| x64 | 9.95 ms | 10 µs | 46 µs | 107 µs | 0 |
| x86 | 11.76 ms | 18 µs | 92 µs | 192 µs | 0 |

Both runs returned 969 candidates. The benchmark measures engine requests. Popup rendering, Windows input routing and application latency are outside its scope.

## Earlier measurements

The original 0.2.0 benchmark used 1,553 entries, 5,119 spellings and 335 context pairs.

| Earlier engine | Startup | Median | 95th percentile | Maximum | Empty results |
| --- | ---: | ---: | ---: | ---: | ---: |
| x64 | 8.19 ms | 10 µs | 44 µs | 110 µs | 0 |
| x86 | 9.14 ms | 15 µs | 63 µs | 137 µs | 0 |

Timings vary by hardware and workload. Run `7arf-check.exe` from a local build to measure performance on another PC.
