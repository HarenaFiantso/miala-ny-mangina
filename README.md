<div align="center">

<h1 style="margin: 0;">Miala ny Mangina (mnm) 🎵</h1>

<p>❝Clean audio, effortlessly — silence stripped, quality kept❞</p>

<div align="center" style="margin-bottom: 1rem; margin-top: 1rem;">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white">
  <img src="https://img.shields.io/badge/Clap-4.4-orange?style=for-the-badge">
  <img src="https://img.shields.io/badge/hound-WAV-blue?style=for-the-badge">
  <img src="https://img.shields.io/badge/minimp3-MP3-red?style=for-the-badge">
  <img src="https://img.shields.io/badge/thiserror-errors-lightgrey?style=for-the-badge">
  <img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge">
</div>

</div>

> [!IMPORTANT]
> This project was built as a learning exercise in idiomatic Rust. Contributions and feedback are welcome.

## What is Miala ny Mangina?

**Miala ny Mangina** is a production-quality CLI tool written in Rust that analyses audio files, detects silent sections using RMS energy analysis, and outputs a clean version with silence stripped out — preserving natural pacing with configurable padding and crossfade.

Built to be fast, correct, and readable. Every module is a lesson in modern Rust.

## Core Features

| Feature                     | Description                                                   | Design Pattern            |
| :-------------------------- | :------------------------------------------------------------ | :------------------------ |
| **WAV & MP3 input**         | Decodes both formats into a unified in-memory float buffer    | Trait-based polymorphism  |
| **Lossless WAV output**     | Always writes 16-bit signed WAV — no quality loss on export   | Single responsibility     |
| **RMS silence detection**   | Analyses 20ms windows of energy to find and classify silence  | DSP pipeline              |
| **Configurable threshold**  | Tune sensitivity from room-noise removal to speech-only cuts  | Builder pattern           |
| **Crossfade at boundaries** | Smooth linear fade prevents audible clicks at every cut point | Zero-cost abstraction     |
| **Padding control**         | Keep natural attack/decay around each sound segment           | Config-driven             |
| **Progress display**        | Live spinner with per-stage status via `indicatif`            | UX polish                 |
| **Typed error handling**    | Every failure mode is a named variant — no string panics      | `thiserror` + `Result<T>` |
| **Full unit test suite**    | Tests live alongside the code in `#[cfg(test)]` blocks        | Rust-idiomatic testing    |

## App Preview

```
Processing: test.wav
⠹ Detecting silence...
⠸ Removing silence...
⠼ Writing output file...

Done! Results:
   Input duration:   42.30s
   Output duration:  31.15s
   Silence removed:  11.15s (26.4%)
   Segments kept:    18
   Processing time:  340ms
   Output file:      test_no_silence.wav
```

## Installation

### Prerequisites

Install Rust via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build

```bash
cd miala-ny-mangina

# Debug build — fast compile, use for development
cargo build

# Release build — optimised binary, use for real work
cargo build --release
```

Binaries land at `target/debug/silence_remover`

## Usage

```bash
# Basic — output is auto-named alongside the input file
./target/debug/mnm test.mp3

# Specify an output path
./target/debug/mnm test.wav --output test_output.wav

# More aggressive removal (shorter minimum silence, higher sensitivity)
./target/debug/mnm test.mp3 --threshold 0.02 --min-silence-ms 200

# Preserve natural pacing (only remove long gaps)
./target/debug/mnm test.wav --min-silence-ms 800 --padding-ms 100

# Verbose mode — see exactly what was detected
./target/debug/mnm test.wav --verbose

# Disable crossfade (hard cuts at boundaries)
./target/debug/mnm test.wav --no-crossfade
```

## All Options

| Flag               | Default      | Description                                 |
| :----------------- | :----------- | :------------------------------------------ |
| `INPUT`            | _(required)_ | Input audio file — WAV or MP3               |
| `-o, --output`     | auto-named   | Output file path                            |
| `--threshold`      | `0.01`       | RMS energy below this = silence (0.0–1.0)   |
| `--window-ms`      | `20`         | Analysis window size in milliseconds        |
| `--min-silence-ms` | `300`        | Minimum silence duration to remove          |
| `--padding-ms`     | `50`         | Padding kept around each non-silent segment |
| `--no-crossfade`   | off          | Disable fade-in/out at cut boundaries       |
| `--crossfade-ms`   | `10`         | Crossfade duration in milliseconds          |
| `-v, --verbose`    | off          | Print detailed per-stage progress           |

## Tuning Guide

### `--threshold` — the most important knob

| Value   | Behaviour                                                  |
| :------ | :--------------------------------------------------------- |
| `0.005` | Very sensitive — removes near-silence including room noise |
| `0.01`  | **Default** — ideal for podcasts, interviews, lectures     |
| `0.02`  | Moderate — only removes clear silence, keeps quiet sounds  |
| `0.05`  | Aggressive — only removes near-complete silence            |

> [!TIP]
> If speech starts are being clipped, **lower** the threshold. If background noise is being kept as non-silent, **raise** it.

### `--min-silence-ms` — how long a silence must be before it's cut

| Value        | Behaviour                                       |
| :----------- | :---------------------------------------------- |
| `100–200ms`  | Aggressive — removes short pauses between words |
| `300ms`      | **Default** — removes pauses between sentences  |
| `500–1000ms` | Conservative — only removes long gaps           |

### `--padding-ms` — breathing room around each segment

Too low clips the natural start/end of words. Too high leaves audible silence around cuts. The `50ms` default works well for most speech content.

## Running Tests

```bash
# Run the full suite
cargo test

# Run with printed output (useful for seeing test internals)
cargo test -- --nocapture
```

## Architecture

```
src/
├── main.rs        ← CLI parsing (clap) + entry point
├── error.rs       ← All error types (thiserror)
├── config.rs      ← Configuration + Builder pattern
├── audio.rs       ← AudioBuffer, Segment data types
├── decoder.rs     ← Decoder trait + WAV/MP3 implementations
├── detector.rs    ← Silence detection via RMS energy analysis
├── processor.rs   ← Segment assembly + crossfade
├── encoder.rs     ← WAV output writer
└── pipeline.rs    ← Orchestrates the full workflow
```

### Design Principles

| Principle                       | Where it appears                                     |
| :------------------------------ | :--------------------------------------------------- |
| **Trait-based polymorphism**    | `Decoder` trait → `WavDecoder`, `Mp3Decoder`         |
| **Builder pattern**             | `Config::builder().threshold(0.01).build()`          |
| **Result-based error handling** | Every fallible function returns `Result<T>`          |
| **Typed errors**                | `SilenceRemoverError` enum via `thiserror`           |
| **Single responsibility**       | Each module has exactly one job                      |
| **No magic numbers**            | All constants live in `Config`                       |
| **Zero-cost abstractions**      | Traits and iterators compile to optimal machine code |

### How the algorithm works

```
Input audio (f32 samples, normalised to [-1.0, 1.0])
        │
        ▼
  Split into 20ms windows
  e.g. 44100 Hz → 882 samples per window
        │
        ▼
  Compute RMS energy per window
  RMS = sqrt( mean( sampleᵢ² ) )
        │
        ▼
  Classify each window
  RMS < threshold → SILENT
  RMS ≥ threshold → ACTIVE
        │
        ▼
  Merge nearby active segments
  Fill gaps shorter than min_silence_ms
        │
        ▼
  Add padding around each segment
  Expand ±padding_ms at every boundary
        │
        ▼
  Concatenate segments
  Apply crossfade to avoid clicks
        │
        ▼
  Output WAV file
```
