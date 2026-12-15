//! Página de demonstração embutida: o mesmo arquivo de exemplo/pagina.html,
//! auditado de forma determinística e offline (sem datas, sem rede).

use crate::nucleo::{auditar, Auditoria};

pub const PAGINA_DEMO: &str = include_str!("../exemplo/pagina.html");

pub fn auditoria_demo() -> Auditoria {
    auditar(PAGINA_DEMO)
}
