# Changelog

## 1.0.0 — 2026-12-15

- Lançamento inicial do ARA 706 · Auditor de Acessibilidade (família 7xx,
  Engenharia & Qualidade).
- Parser HTML local em Rust (só stdlib, nenhuma crate externa) com
  checagens WCAG 2.1: `lang`, `<title>`, `<h1>` único, saltos de
  hierarquia de headings, `img` sem `alt`/`alt` vazio, link sem texto ou
  genérico ("clique aqui"), `input` sem label, `button` sem texto,
  `tabindex` positivo, `id` duplicado, viewport que bloqueia zoom e
  contraste de cor de estilos inline.
- Contraste WCAG de verdade: luminância relativa, razão de 1:1 a 21:1,
  AA 4,5:1 (texto normal) / 3,0:1 (texto grande) e AAA 7,0:1 / 4,5:1.
- Score determinístico de 0 a 100 com severidades (crítica/alta/média/baixa).
- CLI: `demo`, `auditar <arquivo.html> [--json]`,
  `contraste <#fg> <#bg> [--grande]`, `grafico`, `serve`, `--version`,
  `--help`. `auditar` sai com código 1 havendo problema crítico.
- Interface web-objeto: rampa e corrimão de prédio público com placas
  táteis em http://127.0.0.1:7060/ (HTML/CSS/JS inline, sem CDN), com
  prancheta do fiscal para auditar HTML colado e medidor de contraste.
- API JSON local: `GET /api/health`, `GET /api/demo`,
  `POST /api/auditar`, `POST /api/contraste`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
