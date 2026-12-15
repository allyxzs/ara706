//! JSON manual (só stdlib): serialização da auditoria e leitura de campos
//! simples do corpo das requisições POST.

use crate::nucleo::{Auditoria, AvaliacaoContraste};

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn num(v: f64) -> String {
    format!("{:.2}", v)
}

pub fn auditoria_json(a: &Auditoria) -> String {
    let problemas: Vec<String> = a
        .problemas
        .iter()
        .map(|p| {
            format!(
                "{{\"regra\":{},\"severidade\":{},\"criterio\":{},\"mensagem\":{},\"linha\":{}}}",
                texto_json(p.regra),
                texto_json(p.severidade),
                texto_json(p.criterio),
                texto_json(&p.mensagem),
                p.linha
            )
        })
        .collect();
    let headings: Vec<String> = a
        .headings
        .iter()
        .map(|(n, t)| format!("{{\"nivel\":{},\"texto\":{}}}", n, texto_json(t)))
        .collect();
    let contrastes: Vec<String> = a
        .contrastes
        .iter()
        .map(|c| {
            format!(
                "{{\"fg\":{},\"bg\":{},\"razao\":{},\"grande\":{},\"minimo_aa\":{},\"aa\":{},\"aaa\":{},\"linha\":{},\"origem\":{}}}",
                texto_json(&c.fg),
                texto_json(&c.bg),
                num(c.razao),
                c.grande,
                num(c.minimo_aa),
                c.aa,
                c.aaa,
                c.linha,
                texto_json(&c.origem)
            )
        })
        .collect();
    format!(
        "{{\"score\":{},\"veredito\":{},\"total_problemas\":{},\"criticas\":{},\"altas\":{},\"medias\":{},\"baixas\":{},\"titulo\":{},\"lang\":{},\"imagens\":{},\"links\":{},\"inputs\":{},\"headings\":[{}],\"contrastes\":[{}],\"problemas\":[{}]}}",
        a.score,
        texto_json(a.veredito),
        a.problemas.len(),
        a.criticas,
        a.altas,
        a.medias,
        a.baixas,
        a.titulo.as_deref().map(texto_json).unwrap_or_else(|| "null".into()),
        a.lang.as_deref().map(texto_json).unwrap_or_else(|| "null".into()),
        a.imagens,
        a.links,
        a.inputs,
        headings.join(","),
        contrastes.join(","),
        problemas.join(",")
    )
}

pub fn contraste_json(c: &AvaliacaoContraste) -> String {
    format!(
        "{{\"fg\":{},\"bg\":{},\"razao\":{},\"grande\":{},\"minimo_aa\":{},\"minimo_aaa\":{},\"aa\":{},\"aaa\":{}}}",
        texto_json(&c.fg),
        texto_json(&c.bg),
        num(c.razao),
        c.grande,
        num(c.minimo_aa),
        num(c.minimo_aaa),
        c.aa,
        c.aaa
    )
}

/// Lê um campo string de um objeto JSON simples, decodificando escapes
/// (\" \\ \/ \n \r \t \b \f \uXXXX com pares de substituição).
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = corpo.find(&chave)? + chave.len();
    let resto = corpo[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    let mut code = u32::from_str_radix(&hex, 16).ok()?;
                    if (0xD800..0xDC00).contains(&code) {
                        // par de substituição
                        let mut copia = it.clone();
                        if copia.next() == Some('\\') && copia.next() == Some('u') {
                            let hex2: String = copia.by_ref().take(4).collect();
                            if let Ok(baixo) = u32::from_str_radix(&hex2, 16) {
                                if (0xDC00..0xE000).contains(&baixo) {
                                    code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
                                    it = copia;
                                }
                            }
                        }
                    }
                    out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                }
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn campo_bool(corpo: &str, campo: &str) -> Option<bool> {
    let chave = format!("\"{campo}\"");
    let pos = corpo.find(&chave)? + chave.len();
    let resto = corpo[pos..].trim_start().strip_prefix(':')?.trim_start();
    if resto.starts_with("true") {
        Some(true)
    } else if resto.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
