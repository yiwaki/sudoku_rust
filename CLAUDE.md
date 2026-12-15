# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 概要

Rust で書いた数独ソルバーを PyO3 + rust-numpy で Python から使えるようにしたもの。maturin でビルドし、PyPI に `sudoku-rust` として公開している。Python API は `solve(x)` と `check(x)` の 2 つで、どちらも 9×9 の `np.uint16` 配列(0 = 空きマス)を受け取る。`README.md` は GitHub 用、`README_PYPI.md` は PyPI の説明文(`pyproject.toml` で指定)。

## コマンド

環境は `uv` で管理する。maturin と cargo-llvm-cov は `make_env.ps1` / `make_env.sh` でインストールされる。

- `make develop`: 拡張モジュールをビルドして `.venv` に入れる(`maturin develop --release`)。**Python のテストの前に必ず実行すること。** テストはインストール済みのモジュールを import するので、再ビルドしないと Rust の変更が Python 側に反映されない。
- `make test`: `cargo test --lib -- --nocapture` のあと `uv run pytest -v`
- `make check`: `cargo clippy`
- `make cover`: `cargo llvm-cov` でカバレッジ HTML を作る(`lib.rs` は除外)
- `make sample`: `uv run python py/sample.py data/evil_2.csv`

テストを 1 つだけ実行する場合:
- Rust: `cargo test --lib solve_test -- --nocapture`(テスト名で絞り込み)
- Python: `uv run pytest tests/py/test_solve.py::test_solve_easy -v`(テストが `data/*.csv` を相対パスで読むので、リポジトリのルートで実行する)

Python の lint / format: `uv run ruff check` / `uv run ruff format`。`ruff.toml` が `pyproject.toml` の `[tool.ruff]` より優先されるので、lint 設定を変えるときは `ruff.toml` を編集する。

## アーキテクチャ

- `src/lib.rs`: PyO3 との境界だけを担当する。入力が 9×9 で値が 0〜9 か確認し(違えば `ValueError`)、`ArrayView2<u16>` と `Matrix` を相互変換し、結果が `None` のときは `ValueError("No solution found")` にする。`__version__` も `CARGO_PKG_VERSION` から設定している。型スタブは `sudoku_rust/sudoku_rust.pyi` にあり、Python API を変えたら合わせて更新する。
- `src/sudoku/matrix.rs`: `Matrix` は `[[u16; 9]; 9]` のラッパーで、`(row, col)` の `Address` でアクセスする。盤面の位置計算のヘルパー(`cell_no_to_addr`、`addr_to_block_no`、Row/Column/Square 各ブロック用の `block_range`。番号の振り方は冒頭のコメントにある)と、整数形式(数字 1〜9)とビットマップ形式の相互変換もここにある。
- `src/sudoku/matrix/bitmap.rs`: 候補の集合を 9 ビットの `u16` ビットマップで表す(`FULL_BIT` = 全候補)。`ForEachBit` は立っているビットを上位から順に返す。
- `src/sudoku.rs`: ソルバー本体。`solve()` でビットマップ形式に変換し、`sudoku_solver(cell_no)` がマスを行優先の順に深さ優先でバックトラックする。候補ビットごとに `prune_in_blocks_including` が盤面を複製してそのマスを確定させ、同じ行・列・3×3 ブロックの他のマスからそのビットを消す。候補が無くなるマスが出た時点でその枝は失敗(`None`)になる。`check()` は完成した盤面が正しいか判定する。

コードは明示的なループや変更よりも、イテレータ中心の関数型スタイル(`try_for_each`、`find_map`、`Option` のチェーン)で書かれている。

### テストの構成

Rust のユニットテストは `tests/rust/*.rs` にあるが、Cargo の統合テストでは**ない**。各ソースファイルが `#[cfg(test)] #[path = "../tests/rust/<name>.rs"] mod tests;` で子モジュールとして取り込んでいるので、テストから `use super::*` で非公開の要素にアクセスできる。Rust のテストを追加するときは対応するファイルに書く。crate は `cdylib` のみなので、`cargo test --lib` で実行する。

Python のテスト(`tests/py/`)は `data/*.csv` の問題を解く。エラー時の動作もテストしている: `bad_1.csv` は解が無い(`ValueError: No solution found`)、`bad_2.csv` は 9×9 でない(形状についての `ValueError`)、dtype が `uint16` 以外だと `TypeError` になる。

## CI / リリース

`.github/workflows/CI.yml`(maturin-action)は、`main`/`master`/`develop` への push、PR、タグのときに Rust と Python のテスト(`test` ジョブ。Linux/Windows/macOS)を実行し、複数プラットフォーム向けの wheel をビルドする。タグを push すると、すべて成功した場合に `uv publish` で PyPI に公開される。`test` ジョブは NumPy の下限でもテストするので、`pyproject.toml` の下限を変えたら `CI.yml` も合わせる。パッケージのバージョンは `Cargo.toml` から取られる(`pyproject.toml` で `dynamic = ["version"]`)。
