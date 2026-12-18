.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1779 demo
serve: build
	./bin/ara1779 serve
grafico: build
	./bin/ara1779 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1779 grafico /tmp/ara1779-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1779-grafico-check.svg
	./bin/ara1779 demo > /dev/null
	./bin/ara1779 analyze exemplo/lances.json > /dev/null
clean:
	cargo clean
