# ARA 548 — Segundo Cérebro
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara548 demo

serve: build
	./bin/ara548 serve

grafico: build
	./bin/ara548 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara548 grafico /tmp/grafico-548.svg
	diff assets/grafico.svg /tmp/grafico-548.svg

clean:
	cargo clean
