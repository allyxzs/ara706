# ARA 706 — Auditor de Acessibilidade
.PHONY: build test demo auditar contraste serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara706 demo

auditar: build
	./bin/ara706 auditar exemplo/pagina.html

contraste: build
	./bin/ara706 contraste '#999999' '#ffffff'

serve: build
	./bin/ara706 serve

grafico: build
	./bin/ara706 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara706 grafico /tmp/grafico-706.svg
	diff assets/grafico.svg /tmp/grafico-706.svg

clean:
	cargo clean
