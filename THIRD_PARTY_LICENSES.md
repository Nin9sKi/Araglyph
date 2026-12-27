# Third-Party Open-Source Licenses & Attributions

Araglyph itself is Copyright (c) 2026 I.Y. (Nin9sKi) and licensed under the
**Araglyph Non-Commercial License v1.0 (Araglyph-NC 1.0)** (see `LICENSE`).

Araglyph incorporates or links against the following independent third-party
open-source projects. Each third-party component remains governed strictly by
its own license and copyright holders.

## Shared Arabic frequency data
The independent word-frequency table in `data/arabic-frequency.tsv`, also
embedded in the offline engine, is adapted from Hermit Dave's
[FrequencyWords Arabic 2018](https://github.com/hermitdave/FrequencyWords/blob/master/content/2018/ar/ar_full.txt),
based on [OpenSubtitles 2018](https://opus.nlpl.eu/OpenSubtitles/corpus/version/OpenSubtitles).
The table is distributed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
The Araglyph non-commercial terms do not apply to this table. Changes include
filtering to Arabic words of 3–18 letters with at least 30 occurrences,
removing triple letter repeats, sorting by spelling and converting to TSV.

## Optional Language Pack
The pack uses Qwen3-4B Q4_K_M (Qwen Team, Apache 2.0) and llama.cpp b9000
(ggml authors, MIT) with the LLVM OpenMP runtime (Apache 2.0 with LLVM
exceptions). Their license texts accompany the separate pack.

## Direct Frameworks & Assets
- **GPUI** (`gpui 0.3.0`, `gpui_platform 0.3.0`, `gpui_platform_windows 0.3.0`, `gpui_renderer_d3d11 0.3.0`)
  - Copyright Zed Industries, Inc. and contributors
  - License: Apache License 2.0 (https://www.apache.org/licenses/LICENSE-2.0)
- **GPUI Component** (`gpui-component 1.1.0`, `gpui-base 1.1.0`, `gpui-kit-assets 1.1.0`)
  - Copyright Longbridge / GPUI Component contributors
  - License: Apache License 2.0 (https://www.apache.org/licenses/LICENSE-2.0)
- **Lucide Icons** (curated SVG subset in `assets/icons/`)
  - Copyright (c) Lucide Contributors (based on Feather Icons, Copyright (c) Cole Bemis)
  - License: ISC License (https://lucide.dev/license)
- **windows-rs** (`windows 0.62.2`, `windows-core 0.62.2`)
  - Copyright (c) Microsoft Corporation
  - License: MIT OR Apache-2.0
- **raw-window-handle** (`0.6.x`)
  - License: MIT OR Apache-2.0 OR Zlib

## Transitive Rust Crate Dependencies
All transitive Rust dependencies are pinned with exact versions and SHA-256
checksums in `Cargo.lock`. Every dependency in the dependency tree uses a
permissive open-source license (`MIT`, `Apache-2.0`, `BSD-2-Clause`,
`BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Zlib`, `BSL-1.0`, `0BSD`, `CC0-1.0`, or
`Unlicense`), with zero copyleft (GPL/LGPL/AGPL) crates.

## Fonts & Dictionaries
- **Fonts:** Araglyph uses built-in Windows system fonts (`Segoe UI`, `Cascadia Mono`, `Consolas`) and bundles no third-party font files.
- **Dictionaries (`data/lexicon.tsv`, `data/bigrams.tsv`):** Authored specifically for Araglyph as independent first-party linguistic data and governed by `LICENSE` (`Araglyph-NC 1.0`). Contains zero Microsoft Maren or third-party proprietary dictionaries, binaries, or assets.
