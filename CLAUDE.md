# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

A Sudoku solver written in Rust and exposed to Python through PyO3 + rust-numpy, built with maturin and published to PyPI as `sudoku-rust`. The Python API is two functions, `solve(x)` and `check(x)`. Both take a 9×9 `np.uint16` array (0 = empty cell). `README.md` is the GitHub readme; `README_PYPI.md` is the PyPI long description (set in `pyproject.toml`).

## Commands

The environment is managed with `uv`; maturin and cargo-llvm-cov are installed by `make_env.ps1` / `make_env.sh`.

- `make develop`: build the extension (`maturin develop --release`) into `.venv`. **Run this before the Python tests.** They import the installed module, so Rust changes don't reach Python until you rebuild.
- `make test`: `cargo test --lib -- --nocapture`, then `uv run pytest -v`
- `make check`: `cargo clippy`
- `make cover`: coverage HTML via `cargo llvm-cov` (excludes `lib.rs`)
- `make sample`: `uv run python py/sample.py data/evil_2.csv`

Single tests:
- Rust: `cargo test --lib solve_test -- --nocapture` (filter by test name)
- Python: `uv run pytest tests/py/test_solve.py::test_solve_easy -v` (run from the repo root, because the tests load `data/*.csv` by relative path)

Python lint/format: `uv run ruff check` / `uv run ruff format`. `ruff.toml` takes precedence over the `[tool.ruff]` section in `pyproject.toml`, so edit `ruff.toml` to change lint settings.

## Architecture

- `src/lib.rs`: the PyO3 boundary only. It checks that the input shape is 9×9, converts `ArrayView2<u16>` ↔ `Matrix`, and maps a `None` result to `ValueError("No solution found")`. It also sets `__version__` from `CARGO_PKG_VERSION`. Type stubs are in `sudoku_rust/sudoku_rust.pyi`; keep them in sync when you change the Python API.
- `src/sudoku/matrix.rs`: `Matrix`, a wrapper around `[[u16; 9]; 9]` indexed by `(row, col)` `Address`. It also holds the geometry helpers (`cell_no_to_addr`, `addr_to_block_no`, `block_range` for the Row/Column/Square block types; the header comment shows the numbering). It converts between integer form (digits 1–9) and bitmap form.
- `src/sudoku/matrix/bitmap.rs`: candidate sets as 9-bit `u16` bitmaps (`FULL_BIT` = all candidates). `ForEachBit` iterates set bits from high to low.
- `src/sudoku.rs`: the solver. `solve()` converts to bitmap form, then `sudoku_solver(cell_no)` runs depth-first backtracking over cells in row-major order. For each candidate bit, `prune_in_blocks_including` clones the matrix, fixes the cell, and clears that bit from its row, column and square peers. A branch fails (`None`) as soon as a peer runs out of candidates. `check()` validates a completed grid.

The code favors a functional, iterator-heavy style (`try_for_each`, `find_map`, `Option` chaining) over explicit loops and mutation.

### Test layout

Rust unit tests live in `tests/rust/*.rs`, but they are **not** Cargo integration tests. Each source file pulls one in as a child module with `#[cfg(test)] #[path = "../tests/rust/<name>.rs"] mod tests;`, so the tests can reach private items through `use super::*`. To add Rust tests, put them in the matching file. The crate is `cdylib`-only, so run them with `cargo test --lib`.

Python tests (`tests/py/`) solve the puzzles in `data/*.csv`. They also cover the error paths: `bad_1.csv` has no solution (`ValueError: No solution found`), `bad_2.csv` is not 9×9 (`ValueError` about the shape), and a non-`uint16` dtype raises `TypeError`.

## CI / release

`.github/workflows/CI.yml` (maturin-action) builds wheels for many platforms on pushes to `main`/`master`, on PRs and on tags. Pushing a tag publishes to PyPI with `uv publish`. The package version comes from `Cargo.toml` (`dynamic = ["version"]` in `pyproject.toml`).
