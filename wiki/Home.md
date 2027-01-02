# SigmaOS-qrencode

QR code generator — UTF-8 block-art and ANSI output for text payloads

**Status:** Beta · stability `scaffold` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `qrencode`, `sigmaos-qrencode`, `qr-generator`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 13 tests green; 6/6 byte-identical vs python-qrcode oracle`
- **Next milestone:** PNG output; mode segmentation; micro-QR

## Overview

QR Code (model 2) generator for SigmaOS — ISO/IEC 18004 compliant
encoder with automatic version selection, error-correction levels,
mask optimization, and PBM/SVG/terminal renderers. Inspired by
`qrencode`(1) and Nayuki's QR generator; clean-room Rust.

## Features

- **Versions 1–40**, automatic best-fit selection per input + EC level.
- **EC levels L/M/Q/H** (~7/15/25/30% recovery).
- **Modes**: numeric, alphanumeric (45-char set), byte — auto-selected
  per input (single-mode; no segment optimization, no Kanji).
- **Reed–Solomon ECC** over GF(256) with correct block interleaving.
- **Mask selection**: all 8 patterns scored with the four ISO penalty
  rules (N1 run-length, N2 2×2 blocks, N3 finder-like patterns, N4 dark
  ratio); lowest penalty wins.
- **Format/version info** BCH-coded and placed per spec (v≥7 version
  blocks included).
- **Renderers**: SVG (crispEdges path), PBM P1 (scaled), UTF-8 block
  text, ANSI half-block terminal output; configurable scale + quiet zone.

## CLI

```sh
sigmaos-qrencode "https://example.com"          # UTF-8 block art to stdout
echo "payload" | sigmaos-qrencode -t ansi       # compact terminal QR
sigmaos-qrencode -l H -o code.svg "secret"      # high-EC SVG file
sigmaos-qrencode -t pbm -s 4 -q 2 "data"        # scaled PBM
```

Options: `-l/--level L|M|Q|H` (default M), `-o/--output FILE`,
`-t/--type svg|pbm|txt|ansi`, `-s/--scale N`, `-q/--quiet N`.
Text comes from args or stdin. Exit codes: 0 ok, 1 data overflow,
2 usage/bad level.

## Library

```rust
use sigmaos_qrencode_lib::{encode, EcLevel};
let q = encode(b"hello", EcLevel::M)?;
println!("version {} mask {} size {}", q.version, q.mask, q.size());
assert!(q.module(0, 0)); // dark finder corner
```

## Verification

- 13 integration tests + 6 ignored oracle tests (`tests/oracle_dev.rs`)
  comparing matrices **byte-for-byte** against python-qrcode
  (`add_data(optimize=0)` — same single-mode semantics): HELLO WORLD,
  URL, 20-digit numeric, sentence at EC=H, mixed case, 300-byte payload.
- All 6 oracle matrices identical, including mask selection.
- Caught during development: N2 penalty must skip col+1 on vertical
  mismatch (non-overlapping eval), and N3 must iterate 11-module
  windows (pattern-B cores can start at n-10..n-7) — both fixed and
  re-verified against the oracle.

## Honest limits

- Single-mode encoding per input (no numeric/alnum/byte segmentation
  like `qrencode -t` optimal splitting); Kanji mode unsupported.
- ECI/micro-QR/structured-append not implemented (model 2 only).
- SVG/PBM renderers are minimal; no PNG output (use a converter).

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-qrencode)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
