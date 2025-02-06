# Seeds - Cryptographic Key Generator and Analyzer

## Overview

Seeds is a Rust-based command-line utility for the generation, analysis, and visualization of
cryptographic key material. It produces structured key sequences and evaluates their statistical
properties through interactive HTML-based visualizations.

## Problem Statement

Cryptographic research and security auditing require large corpora of reproducible key material
for benchmarking. Existing tools lack integrated visualization pipelines suitable for research
workflows. Seeds addresses this by combining high-performance Rust computation with flexible
output and Python-based plotting.

## Features

- High-speed key generation via Rust zero-cost abstractions
- CSV export of combined key datasets
- Interleaved key sequence construction for entropy evaluation
- Interactive HTML scatter plots via JavaScript visualization libraries
- Configurable output: plain text, CSV, HTML

## Architecture and Technical Design

The core logic resides in src/main.rs, which orchestrates the generation pipeline. A companion
Python script (plot_keys.py) reads CSV output and generates HTML visualizations. Cargo manages
dependencies and build configuration.

## Technology Stack

- Language: Rust (2021 edition)
- Build System: Cargo
- Visualization: Python 3, Plotly or Bokeh
- Output Formats: Plain text, CSV, HTML

## Installation Instructions

    git clone <repository-url>
    cd seeds
    cargo build --release
    pip install plotly pandas

## Usage Instructions

    cargo run --release
    python plot_keys.py

## Project Structure

    seeds/
    ├── src/main.rs
    ├── Cargo.toml
    ├── plot_keys.py
    └── generated.txt

## Future Improvements

- CLI argument support for algorithm selection
- Parallel generation via Rayon
- Hardware entropy source integration
- Statistical uniformity unit tests

## License

Research and internal use. See LICENSE for terms.
