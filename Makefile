.PHONY: build test demo grafico serve assets check clean
export PATH := $(HOME)/go-toolchain/bin:$(HOME)/.cargo/bin:$(PATH)
build:
	./bin/ara1507 --version
test:
	cargo test
demo:
	./bin/ara1507 demo
grafico:
	./bin/ara1507 grafico assets/grafico.svg
serve:
	./bin/ara1507 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1507 grafico /tmp/ara1507-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1507-grafico-check.svg
	./bin/ara1507 demo > /dev/null
	./bin/ara1507 calc exemplo/shifts.json > /dev/null
clean:
	cargo clean
