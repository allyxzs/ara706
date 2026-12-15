# ARA 706 · Auditor de Acessibilidade

![Demonstração do ARA 706: o símbolo de acessibilidade sobe a rampa do prédio público enquanto as placas táteis de severidade acendem](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do ARA 706: rampa com corrimão duplo, piso tátil amarelo e placa tátil" width="96">

> **WCAG página por página — cada problema é um degrau que alguém não consegue vencer.**

O ARA 706 é um auditor de acessibilidade **100% local**, em Rust (só a
biblioteca padrão, nenhuma crate externa). Ele lê um arquivo HTML da sua
máquina, roda checagens estáticas das WCAG 2.1 de verdade — incluindo a
matemática de contraste por luminância relativa — e devolve um score de
0 a 100 com cada problema como uma "placa tátil": regra, severidade,
critério WCAG, linha e explicação em português. Nada sai da sua máquina:
sem nuvem, sem conta, sem telemetria.

## O que ele checa

| Regra | Severidade | WCAG | O que procura |
|---|---|---|---|
| `sem-lang` | crítica | 3.1.1 | `<html>` sem `lang` (ou vazio) |
| `sem-title` | crítica | 2.4.2 | página sem `<title>` ou com título vazio |
| `img-sem-alt` | crítica | 1.1.1 | `<img>` sem atributo `alt` |
| `link-sem-texto` | crítica | 2.4.4 | link sem texto, `aria-label` nem `alt` de imagem interna |
| `input-sem-label` | crítica | 1.3.1 | campo sem `<label for>`, `aria-label` ou `aria-labelledby` (placeholder não conta) |
| `button-sem-texto` | crítica | 4.1.2 | botão sem texto nem `aria-label` |
| `viewport-sem-zoom` | alta | 1.4.4 | `user-scalable=no` ou `maximum-scale < 2` |
| `contraste-insuficiente` | alta | 1.4.3 | contraste inline abaixo do AA (4,5:1 normal / 3,0:1 grande) |
| `tabindex-positivo` | alta | 2.4.3 | `tabindex` maior que zero, que embaralha a ordem do Tab |
| `id-duplicado` | alta | 4.1.1 | mesmo `id` repetido na página |
| `sem-h1` | alta | 1.3.1 | página sem título principal |
| `h1-multiplo` | média | 1.3.1 | mais de um `<h1>` |
| `salto-de-heading` | média | 1.3.1 | hierarquia pulando nível (ex.: `h1` → `h3`) |
| `heading-vazio` | média | 1.3.1 | heading sem texto |
| `link-generico` | média | 2.4.4 | "clique aqui", "saiba mais", "aqui"… |
| `sem-viewport` | média | 1.4.10 | sem `<meta name="viewport">` |
| `img-alt-vazio` | baixa | 1.1.1 | `alt=""` sem `role="presentation"` — confirme que é decorativa |
| `sem-doctype` | baixa | 4.1.1 | sem `<!DOCTYPE html>` |

**Score determinístico:** começa em 100 e desconta 6 por problema
crítico, 4 por alto, 2 por médio e 1 por baixo (mínimo 0). Acima de 90,
"rampa suave"; abaixo de 50, "rampa interditada".

**Contraste de verdade:** para cada estilo inline com `color` (e
`background`/`background-color` quando houver; sem fundo declarado,
assume branco e avisa), o auditor lineariza o sRGB, calcula a
luminância relativa WCAG (`0,2126·R + 0,7152·G + 0,0722·B`) e a razão
`(L1 + 0,05) / (L2 + 0,05)`. Texto grande é ≥ 24px, ou ≥ 18,66px em
negrito (limiares da WCAG), lidos do próprio estilo inline.

## Exemplo real (a demo)

A página de demonstração ([`exemplo/pagina.html`](exemplo/pagina.html))
é a página fictícia de uma prefeitura cheia de degraus. Rodando
`./bin/ara706 demo`:

```
ARA 706 · Auditor de Acessibilidade — inspeção de demonstração
Origem: exemplo/pagina.html (embutida)
Score: 43/100 — rampa interditada — corrija as críticas primeiro
Problemas: 14 (5 críticas, 5 altas, 3 médias, 1 baixa)
Inventário: 3 headings, 3 imagens, 3 links, 2 campos de formulário
Título: Prefeitura — Atendimento ao cidadão · lang: (sem lang)
Contrastes inline medidos:
  linha 12: #999999 sobre #ffffff = 2,85:1 (AA REPROVA para texto normal; color + background inline)
  linha 13: #777777 sobre #ffffff = 4,48:1 (AA REPROVA para texto normal; color + background inline)
  linha 14: #1a5c2e sobre #ffffff = 8,03:1 (AA passa para texto grande; color + background inline)
```

Entre as placas: `<html>` sem `lang`, foto da fachada sem `alt`, link
vazio para `/horarios`, campo de nome só com placeholder, botão de
enviar sem texto, viewport com `user-scalable=no`, `tabindex="3"`,
`id="aviso"` duplicado, dois `<h1>`, salto de `h1` para `h3` e um
"clique aqui". Repare no cinza `#777777`: 4,48:1 — reprova no AA por
dois centésimos (o `#767676`, um tom mais escuro, passaria).

![Print da interface: fachada de prédio público com rampa, corrimão duplo, piso tátil, placas de severidade 5/5/3/1 e score 43/100](assets/print.png)

![Gráfico gerado pelo próprio código: a rampa com os degraus de severidade da demo e a régua de contraste](assets/grafico.svg)

## Como rodar (CLI)

Pré-requisito: Rust estável (`cargo`). Nenhuma dependência é baixada.

```sh
cargo build --release
./bin/ara706 demo                                # audita a página de demonstração
./bin/ara706 auditar exemplo/pagina.html         # audita um arquivo seu
./bin/ara706 auditar minha-pagina.html --json    # relatório em JSON
./bin/ara706 contraste '#999999' '#ffffff'       # razão de contraste avulsa
./bin/ara706 contraste '#777777' '#ffffff' --grande
./bin/ara706 grafico assets/grafico.svg          # regenera o gráfico
./bin/ara706 serve                               # interface web local
./bin/ara706 --version
./bin/ara706 --help
```

Exemplo conferido do medidor avulso:

```
$ ./bin/ara706 contraste '#1a5c2e' '#ffffff'
Contraste #1a5c2e sobre #ffffff: 8,03:1 (texto normal)
  AA  (mínimo 4,50:1): passa ✓
  AAA (mínimo 7,00:1): passa ✓
```

Códigos de saída pensados para CI local: `auditar` sai com **1** se
houver problema crítico; `contraste` sai com **1** se reprovar no AA.
As cores aceitas são `#rgb`, `#rrggbb`, `rgb(r, g, b)` e nomes básicos
(`black`, `white`, `red`…).

Ou via Makefile: `make demo`, `make auditar`, `make contraste`,
`make serve`, `make test`, `make check`.

## Interface web — a rampa

```sh
./bin/ara706 serve
# ARA 706 · Auditor de Acessibilidade — rampa em http://127.0.0.1:7060/
```

A página é o objeto: a fachada de um prédio público com a rampa de
acesso, corrimão duplo, piso tátil amarelo e a placa "ENTRADA
ACESSÍVEL". O score fica pendurado no corrimão; descendo pelo caminho
tátil, cada problema vira uma placa com pontinhos em relevo conforme a
severidade. Na **prancheta do fiscal** você cola o HTML da sua página e
inspeciona na hora; o **medidor de contraste** compara duas cores com
os limiares AA/AAA. Tudo em HTML/CSS/JS inline, sem CDN e sem fonte
externa — funciona offline, e a própria página passa nas checagens do
auditor (`lang`, título, labels, viewport com zoom liberado).

## API JSON local

| Rota | O que faz |
|---|---|
| `GET /api/health` | `{"status":"ok","agente":"ara706",…,"porta":7060}` |
| `GET /api/demo` | auditoria completa da página de demonstração |
| `POST /api/auditar` | corpo `{"html":"…"}` (ou HTML puro) → auditoria em JSON |
| `POST /api/contraste` | corpo `{"fg":"#999999","bg":"#ffffff","grande":false}` → razão e vereditos AA/AAA |

```sh
curl -s http://127.0.0.1:7060/api/health
curl -s -X POST http://127.0.0.1:7060/api/contraste \
  -d '{"fg":"#999999","bg":"#ffffff","grande":false}'
# {"fg":"#999999","bg":"#ffffff","razao":2.85,"grande":false,
#  "minimo_aa":4.50,"minimo_aaa":7.00,"aa":false,"aaa":false}
```

## Testes

```sh
cargo test
```

18 testes de integração cobrem as âncoras da demo (score 43, 14
problemas 5/5/3/1, contrastes 2,85 / 4,48 / 8,03), cada regra WCAG
isolada, uma página boa com score 100, a matemática de contraste
(preto/branco = 21:1, simetria, limiares AA/AAA e texto grande), o
JSON, as rotas do servidor (200/400/404/405), a página offline, o
gráfico determinístico e a CLI (demo, `--version`, `--help`, códigos
de saída do `contraste`). O CI (GitHub Actions, ubuntu-24.04) roda os
testes, a demo e confere o `grafico.svg` byte a byte.

## Privacidade e limites honestos

- **Local e privado:** o servidor escuta só em `127.0.0.1:7060`; nenhum
  HTML, cor ou resultado sai da sua máquina. Sem rede, contas ou
  telemetria.
- É uma **checagem estática** do HTML: não executa JavaScript, não lê
  CSS externo nem folhas de estilo em `<style>` (o contraste é medido
  dos estilos inline) e não substitui o teste com leitor de tela e
  navegação por teclado. Pense nele como a inspeção da rampa antes da
  inauguração — ele acha os degraus óbvios para você corrigir primeiro.
- `alt=""` pode ser legítimo em imagem decorativa; por isso é só um
  aviso de severidade baixa, pedindo confirmação da intenção.

## Estrutura

```
src/nucleo.rs    parser HTML + regras WCAG + contraste + score
src/exemplo.rs   página de demonstração embutida (exemplo/pagina.html)
src/grafico.rs   grafico.svg gerado pelo próprio código
src/json.rs      JSON manual (só stdlib)
src/web.rs       servidor 127.0.0.1:7060 + a página-rampa
src/main.rs      CLI (demo/auditar/contraste/grafico/serve)
tests/           testes de integração
exemplo/         pagina.html auditada na demo e nos testes
tools/           make_assets.py (print.png e demo.gif com PIL)
assets/          logo.svg, print.png, demo.gif, grafico.svg
```

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
