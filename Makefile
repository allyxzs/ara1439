.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1439 demo
grafico: build
	./bin/ara1439 grafico assets/grafico.svg
serve: build
	./bin/ara1439 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1439 grafico /tmp/ara1439-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1439-grafico-check.svg
	./bin/ara1439 demo > /dev/null
	./bin/ara1439 star exemplo/estrela.json > /dev/null
clean:
	cargo clean
