clean:
	cargo clean
	uv cache clean
	pytest --cache-clear

check:
	cargo clippy

develop:
	maturin develop --release

test:
	cargo test --lib -- --nocapture
	pytest -v

cover:
	cargo llvm-cov --html --open --ignore-filename-regex lib.rs

doc:
	cargo doc --open

sample:
	python py/sample.py data/evil_2.csv
