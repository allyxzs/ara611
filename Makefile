# ARA 611 — Notificações Inteligentes
.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara611 demo
grafico: build
	./bin/ara611 grafico assets/grafico.svg
serve: build
	./bin/ara611 serve
assets:
	python3 tools/make_assets.py
check: test build
	./bin/ara611 demo
	./bin/ara611 grafico /tmp/grafico-611.svg
	diff assets/grafico.svg /tmp/grafico-611.svg
clean:
	cargo clean
