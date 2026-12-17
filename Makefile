.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1359 demo
serve: build
	./bin/ara1359 serve
grafico: build
	./bin/ara1359 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1359 grafico /tmp/ara1359-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1359-grafico-check.svg
	./bin/ara1359 demo > /dev/null
	./bin/ara1359 plan exemplo/projetos.json > /dev/null
clean:
	cargo clean
