# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with
code in this repository.

## 概要

Rust で書いた数独ソルバーを PyO3 + rust-numpy で Python から使えるようにしたもの。
maturin でビルドし、PyPI に `sudoku-rust` として公開している。

## コマンド

環境は `uv` で管理する。maturin と cargo-llvm-cov は `make_env.ps1` /
`make_env.sh` でインストールされる。

- `make develop`: 拡張モジュールをビルドして `.venv` に入れる
  (`maturin develop --release`)。**Python のテストの前に必ず実行すること。**
  テストはインストール済みのモジュールを import するので、再ビルドしないと
  Rust の変更が Python 側に反映されない。

テストを 1 つだけ実行する場合:

- Rust: `cargo test --lib solve_test -- --nocapture`(テスト名で絞り込み)
- Python: `uv run pytest tests/py/test_solve.py::test_solve_easy -v`
  (テストが `data/*.csv` を相対パスで読むので、リポジトリのルートで実行する)

Python の lint / format: `uv run ruff check` / `uv run ruff format`。
`ruff.toml` が `pyproject.toml` の `[tool.ruff]` より優先されるので、
lint 設定を変えるときは `ruff.toml` を編集する。

## コードの決まり

Python API を変えたら、型スタブ `sudoku_rust/sudoku_rust.pyi` も合わせて更新する。

コードは明示的なループや変更よりも、イテレータ中心の関数型スタイル
(`try_for_each`、`find_map`、`Option` のチェーン)で書かれている。

### テストの構成

Rust のユニットテストは `tests/rust/*.rs` にあるが、Cargo の統合テストでは**ない**。
各ソースファイルが
`#[cfg(test)] #[path = "../tests/rust/<name>.rs"] mod tests;`
で子モジュールとして取り込んでいるので、テストから `use super::*` で
非公開の要素にアクセスできる。Rust のテストを追加するときは対応するファイルに書く。
crate は `cdylib` のみなので、`cargo test --lib` で実行する。

## CI / リリース

タグを push すると、すべて成功した場合に `uv publish` で PyPI に公開される。
`test` ジョブは NumPy の下限でもテストするので、`pyproject.toml` の下限を
変えたら `CI.yml` も合わせる。パッケージのバージョンは `Cargo.toml` から取られる
(`pyproject.toml` で `dynamic = ["version"]`)。
