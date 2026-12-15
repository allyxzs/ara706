//! ARA 706 · Auditor de Acessibilidade — WCAG página por página, 100% local.
//!
//! Parser HTML próprio (só stdlib) com checagens WCAG 2.1: lang, título,
//! headings, alt, links, labels, botões, tabindex, ids, viewport e
//! contraste de cor por luminância relativa. Nenhuma crate externa,
//! nenhuma rede (o servidor escuta apenas em 127.0.0.1:7060).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
