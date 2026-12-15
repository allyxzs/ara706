//! Núcleo do ARA 706 · Auditor de Acessibilidade.
//!
//! Parser HTML local (só stdlib) + checagens WCAG 2.1 de verdade:
//! idioma, título, hierarquia de headings, alt de imagens, texto de links
//! e botões, label de inputs, tabindex positivo, id duplicado, viewport
//! que bloqueia zoom e contraste de cor (luminância relativa WCAG,
//! AA 4.5:1 texto normal / 3.0:1 texto grande) de estilos inline.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Problema {
    pub regra: &'static str,
    pub severidade: &'static str, // critica | alta | media | baixa
    pub criterio: &'static str,   // critério WCAG 2.1
    pub mensagem: String,
    pub linha: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContrasteAchado {
    pub fg: String,
    pub bg: String,
    pub razao: f64,
    pub grande: bool,
    pub minimo_aa: f64,
    pub aa: bool,
    pub aaa: bool,
    pub linha: usize,
    pub origem: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Auditoria {
    pub score: i32,
    pub veredito: &'static str,
    pub problemas: Vec<Problema>,
    pub criticas: usize,
    pub altas: usize,
    pub medias: usize,
    pub baixas: usize,
    pub titulo: Option<String>,
    pub lang: Option<String>,
    pub headings: Vec<(u8, String)>,
    pub imagens: usize,
    pub links: usize,
    pub inputs: usize,
    pub contrastes: Vec<ContrasteAchado>,
}

#[derive(Debug, Clone)]
struct Elemento {
    nome: String,
    attrs: Vec<(String, String)>,
    linha: usize,
    fim: usize, // posição logo após o '>' da abertura
    fechamento: bool,
}

impl Elemento {
    fn attr(&self, nome: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == nome)
            .map(|(_, v)| v.as_str())
    }
    fn tem_attr(&self, nome: &str) -> bool {
        self.attrs.iter().any(|(k, _)| k == nome)
    }
}

fn linha_de(html: &str, pos: usize) -> usize {
    html[..pos.min(html.len())].matches('\n').count() + 1
}

/// Tokeniza as tags do HTML respeitando aspas nos atributos e pulando
/// comentários. Não é um parser de DOM completo — é um scanner honesto
/// para as checagens estáticas de acessibilidade.
fn parse_tags(html: &str) -> Vec<Elemento> {
    let bytes = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if html[i..].starts_with("<!--") {
            match html[i + 4..].find("-->") {
                Some(f) => i += 4 + f + 3,
                None => break,
            }
            continue;
        }
        // acha o '>' fora de aspas
        let mut j = i + 1;
        let mut aspas: Option<u8> = None;
        while j < bytes.len() {
            match (aspas, bytes[j]) {
                (Some(q), c) if c == q => aspas = None,
                (None, b'"') | (None, b'\'') => aspas = Some(bytes[j]),
                (None, b'>') => break,
                _ => {}
            }
            j += 1;
        }
        if j >= bytes.len() {
            break;
        }
        let dentro = &html[i + 1..j];
        let linha = linha_de(html, i);
        i = j + 1;
        let dentro = dentro.trim();
        if dentro.is_empty() || dentro.starts_with('!') || dentro.starts_with('?') {
            continue; // doctype, declarações
        }
        let (fechamento, resto) = match dentro.strip_prefix('/') {
            Some(r) => (true, r.trim_start()),
            None => (false, dentro),
        };
        let resto = resto.trim_end_matches('/').trim_end();
        let mut partes = resto.splitn(2, |c: char| c.is_whitespace());
        let nome = partes.next().unwrap_or("").to_lowercase();
        if nome.is_empty() || !nome.chars().next().unwrap().is_ascii_alphabetic() {
            continue;
        }
        let attrs = if fechamento {
            Vec::new()
        } else {
            parse_attrs(partes.next().unwrap_or(""))
        };
        out.push(Elemento {
            nome,
            attrs,
            linha,
            fim: i,
            fechamento,
        });
    }
    out
}

fn parse_attrs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        while i < chars.len() && (chars[i].is_whitespace() || chars[i] == '/') {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let ini = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' {
            i += 1;
        }
        let nome: String = chars[ini..i].iter().collect::<String>().to_lowercase();
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let mut valor = String::new();
        if i < chars.len() && chars[i] == '=' {
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                let q = chars[i];
                i += 1;
                let ini = i;
                while i < chars.len() && chars[i] != q {
                    i += 1;
                }
                valor = chars[ini..i].iter().collect();
                if i < chars.len() {
                    i += 1;
                }
            } else {
                let ini = i;
                while i < chars.len() && !chars[i].is_whitespace() {
                    i += 1;
                }
                valor = chars[ini..i].iter().collect();
            }
        }
        if !nome.is_empty() {
            out.push((nome, valor));
        }
    }
    out
}

fn decodificar(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Texto interno de um elemento (tags removidas, entidades básicas
/// decodificadas, espaços colapsados).
fn texto_interno(html: &str, el: &Elemento) -> String {
    let fecha = format!("</{}", el.nome);
    let resto = &html[el.fim.min(html.len())..];
    let fim = resto.to_lowercase().find(&fecha).unwrap_or(resto.len());
    let bruto = &resto[..fim];
    let mut texto = String::new();
    let mut dentro_tag = false;
    for c in bruto.chars() {
        match c {
            '<' => dentro_tag = true,
            '>' => dentro_tag = false,
            _ if !dentro_tag => texto.push(c),
            _ => {}
        }
    }
    decodificar(&texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------- Contraste WCAG ----------

/// Aceita #rgb, #rrggbb, rgb(r, g, b) e nomes básicos de cor CSS.
pub fn cor_rgb(s: &str) -> Option<(u8, u8, u8)> {
    let s = s.trim().to_lowercase();
    let nomeada = match s.as_str() {
        "black" => Some((0, 0, 0)),
        "white" => Some((255, 255, 255)),
        "red" => Some((255, 0, 0)),
        "green" => Some((0, 128, 0)),
        "blue" => Some((0, 0, 255)),
        "yellow" => Some((255, 255, 0)),
        "gray" | "grey" => Some((128, 128, 128)),
        "silver" => Some((192, 192, 192)),
        "maroon" => Some((128, 0, 0)),
        "navy" => Some((0, 0, 128)),
        "purple" => Some((128, 0, 128)),
        "orange" => Some((255, 165, 0)),
        _ => None,
    };
    if nomeada.is_some() {
        return nomeada;
    }
    if let Some(hex) = s.strip_prefix('#') {
        let hex = hex.trim();
        if hex.len() == 3 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let v: Vec<u8> = hex
                .chars()
                .map(|c| u8::from_str_radix(&format!("{c}{c}"), 16).unwrap())
                .collect();
            return Some((v[0], v[1], v[2]));
        }
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let p = |a: usize| u8::from_str_radix(&hex[a..a + 2], 16).ok();
            return Some((p(0)?, p(2)?, p(4)?));
        }
        return None;
    }
    if let Some(dentro) = s.strip_prefix("rgb(").and_then(|r| r.strip_suffix(')')) {
        let partes: Vec<&str> = dentro.split(',').collect();
        if partes.len() == 3 {
            let mut v = [0u8; 3];
            for (i, p) in partes.iter().enumerate() {
                v[i] = p.trim().parse::<f64>().ok()?.round().clamp(0.0, 255.0) as u8;
            }
            return Some((v[0], v[1], v[2]));
        }
    }
    None
}

pub fn cor_hex(c: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// Luminância relativa WCAG 2.1: lineariza sRGB e pondera 0.2126/0.7152/0.0722.
pub fn luminancia(c: (u8, u8, u8)) -> f64 {
    let canal = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c.0) + 0.7152 * canal(c.1) + 0.0722 * canal(c.2)
}

/// Razão de contraste WCAG: (L1 + 0.05) / (L2 + 0.05), de 1.0 a 21.0.
pub fn razao_contraste(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (la, lb) = (luminancia(a), luminancia(b));
    let (maior, menor) = if la >= lb { (la, lb) } else { (lb, la) };
    (maior + 0.05) / (menor + 0.05)
}

#[derive(Debug, Clone, PartialEq)]
pub struct AvaliacaoContraste {
    pub fg: String,
    pub bg: String,
    pub razao: f64,
    pub grande: bool,
    pub minimo_aa: f64,
    pub minimo_aaa: f64,
    pub aa: bool,
    pub aaa: bool,
}

/// AA: 4.5:1 texto normal, 3.0:1 texto grande. AAA: 7.0:1 / 4.5:1.
pub fn avaliar_contraste(fg: (u8, u8, u8), bg: (u8, u8, u8), grande: bool) -> AvaliacaoContraste {
    let razao = razao_contraste(fg, bg);
    let minimo_aa = if grande { 3.0 } else { 4.5 };
    let minimo_aaa = if grande { 4.5 } else { 7.0 };
    AvaliacaoContraste {
        fg: cor_hex(fg),
        bg: cor_hex(bg),
        razao,
        grande,
        minimo_aa,
        minimo_aaa,
        aa: razao >= minimo_aa,
        aaa: razao >= minimo_aaa,
    }
}

fn estilo_inline(style: &str) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    for decl in style.split(';') {
        if let Some((k, v)) = decl.split_once(':') {
            mapa.insert(
                k.trim().to_lowercase(),
                v.trim().trim_end_matches("!important").trim().to_lowercase(),
            );
        }
    }
    mapa
}

/// Texto grande WCAG: ≥ 24px, ou ≥ 18.66px (14pt) em negrito.
fn texto_grande(estilo: &HashMap<String, String>) -> bool {
    let tamanho_px = estilo.get("font-size").and_then(|v| {
        let v = v.trim();
        if let Some(n) = v.strip_suffix("px") {
            n.trim().parse::<f64>().ok()
        } else if let Some(n) = v.strip_suffix("pt") {
            n.trim().parse::<f64>().ok().map(|pt| pt * 96.0 / 72.0)
        } else if let Some(n) = v.strip_suffix("rem").or_else(|| v.strip_suffix("em")) {
            n.trim().parse::<f64>().ok().map(|em| em * 16.0)
        } else {
            None
        }
    });
    let negrito = estilo
        .get("font-weight")
        .map(|v| v == "bold" || v.parse::<u32>().map(|n| n >= 700).unwrap_or(false))
        .unwrap_or(false);
    match tamanho_px {
        Some(px) => px >= 24.0 || (negrito && px >= 18.66),
        None => false,
    }
}

// ---------- Auditoria ----------

const LINKS_GENERICOS: &[&str] = &[
    "clique aqui",
    "aqui",
    "saiba mais",
    "leia mais",
    "veja mais",
    "click here",
    "here",
    "mais",
    "link",
];

fn peso(severidade: &str) -> i32 {
    match severidade {
        "critica" => 6,
        "alta" => 4,
        "media" => 2,
        _ => 1,
    }
}

fn ordem_severidade(s: &str) -> u8 {
    match s {
        "critica" => 0,
        "alta" => 1,
        "media" => 2,
        _ => 3,
    }
}

pub fn auditar(html: &str) -> Auditoria {
    let elementos = parse_tags(html);
    let aberturas: Vec<&Elemento> = elementos.iter().filter(|e| !e.fechamento).collect();
    let mut problemas: Vec<Problema> = Vec::new();
    let mut add = |regra, severidade, criterio, mensagem: String, linha| {
        problemas.push(Problema {
            regra,
            severidade,
            criterio,
            mensagem,
            linha,
        });
    };

    // doctype
    if !html.trim_start().to_lowercase().starts_with("<!doctype") {
        add(
            "sem-doctype",
            "baixa",
            "4.1.1",
            "Página sem <!DOCTYPE html>: o navegador entra em modo quirks.".into(),
            1,
        );
    }

    // lang
    let html_el = aberturas.iter().find(|e| e.nome == "html");
    let lang = html_el.and_then(|e| e.attr("lang")).map(|s| s.trim().to_string());
    match (&html_el, &lang) {
        (Some(el), None) => add(
            "sem-lang",
            "critica",
            "3.1.1",
            "<html> sem atributo lang: o leitor de tela não sabe o idioma da página.".into(),
            el.linha,
        ),
        (Some(el), Some(l)) if l.is_empty() => add(
            "sem-lang",
            "critica",
            "3.1.1",
            "Atributo lang vazio no <html>.".into(),
            el.linha,
        ),
        (None, _) => add(
            "sem-lang",
            "critica",
            "3.1.1",
            "Documento sem elemento <html lang=\"...\">.".into(),
            1,
        ),
        _ => {}
    }

    // title
    let titulo_el = aberturas.iter().find(|e| e.nome == "title");
    let titulo = titulo_el.map(|e| texto_interno(html, e));
    match &titulo {
        None => add(
            "sem-title",
            "critica",
            "2.4.2",
            "Página sem <title>: é o primeiro anúncio do leitor de tela e o nome da aba.".into(),
            1,
        ),
        Some(t) if t.is_empty() => add(
            "sem-title",
            "critica",
            "2.4.2",
            "<title> vazio.".into(),
            titulo_el.unwrap().linha,
        ),
        _ => {}
    }

    // viewport
    let viewport = aberturas
        .iter()
        .find(|e| e.nome == "meta" && e.attr("name").map(|n| n.eq_ignore_ascii_case("viewport")).unwrap_or(false));
    match viewport {
        None => add(
            "sem-viewport",
            "media",
            "1.4.10",
            "Sem <meta name=\"viewport\">: a página não se adapta ao celular.".into(),
            1,
        ),
        Some(el) => {
            let conteudo = el.attr("content").unwrap_or("").to_lowercase();
            let bloqueia = conteudo.contains("user-scalable=no")
                || conteudo.contains("user-scalable=0")
                || conteudo
                    .split(',')
                    .filter_map(|p| p.trim().strip_prefix("maximum-scale="))
                    .any(|v| v.trim().parse::<f64>().map(|n| n < 2.0).unwrap_or(false));
            if bloqueia {
                add(
                    "viewport-sem-zoom",
                    "alta",
                    "1.4.4",
                    "Viewport bloqueia o zoom (user-scalable=no ou maximum-scale < 2): quem tem baixa visão não consegue ampliar.".into(),
                    el.linha,
                );
            }
        }
    }

    // headings
    let mut headings: Vec<(u8, String)> = Vec::new();
    let mut nivel_anterior: u8 = 0;
    let mut h1s = 0usize;
    for el in aberturas.iter().filter(|e| {
        e.nome.len() == 2 && e.nome.starts_with('h') && e.nome[1..].chars().all(|c| ('1'..='6').contains(&c))
    }) {
        let nivel: u8 = el.nome[1..].parse().unwrap();
        let texto = texto_interno(html, el);
        if texto.is_empty() {
            add(
                "heading-vazio",
                "media",
                "1.3.1",
                format!("<h{nivel}> vazio: vira um degrau sem placa na navegação por títulos."),
                el.linha,
            );
        }
        if nivel == 1 {
            h1s += 1;
            if h1s > 1 {
                add(
                    "h1-multiplo",
                    "media",
                    "1.3.1",
                    format!("Mais de um <h1> na página (\"{texto}\"): o título principal deve ser único."),
                    el.linha,
                );
            }
        }
        if nivel_anterior > 0 && nivel > nivel_anterior + 1 {
            add(
                "salto-de-heading",
                "media",
                "1.3.1",
                format!(
                    "Salto de hierarquia: <h{nivel_anterior}> direto para <h{nivel}> (\"{texto}\"), pulando um nível."
                ),
                el.linha,
            );
        }
        nivel_anterior = nivel;
        headings.push((nivel, texto));
    }
    if h1s == 0 {
        add(
            "sem-h1",
            "alta",
            "1.3.1",
            "Página sem <h1>: falta a placa principal da rampa.".into(),
            1,
        );
    }

    // ids duplicados + tabindex positivo
    let mut ids: HashMap<String, usize> = HashMap::new();
    for el in &aberturas {
        if let Some(id) = el.attr("id") {
            if !id.is_empty() {
                if let Some(&primeira) = ids.get(id) {
                    add(
                        "id-duplicado",
                        "alta",
                        "4.1.1",
                        format!("id=\"{id}\" repetido (primeira vez na linha {primeira}): labels e âncoras apontam para o lugar errado."),
                        el.linha,
                    );
                } else {
                    ids.insert(id.to_string(), el.linha);
                }
            }
        }
        if let Some(tab) = el.attr("tabindex") {
            if let Ok(n) = tab.trim().parse::<i32>() {
                if n > 0 {
                    add(
                        "tabindex-positivo",
                        "alta",
                        "2.4.3",
                        format!("<{}> com tabindex=\"{n}\": tabindex positivo embaralha a ordem natural do Tab.", el.nome),
                        el.linha,
                    );
                }
            }
        }
    }

    // imagens
    let imagens: Vec<&&Elemento> = aberturas.iter().filter(|e| e.nome == "img").collect();
    for el in &imagens {
        let decorativa = el.attr("role").map(|r| r == "presentation" || r == "none").unwrap_or(false)
            || el.attr("aria-hidden").map(|v| v == "true").unwrap_or(false);
        match el.attr("alt") {
            None => add(
                "img-sem-alt",
                "critica",
                "1.1.1",
                format!(
                    "<img src=\"{}\"> sem atributo alt: o leitor de tela anuncia só o nome do arquivo.",
                    el.attr("src").unwrap_or("")
                ),
                el.linha,
            ),
            Some(alt) if alt.trim().is_empty() && !decorativa => add(
                "img-alt-vazio",
                "baixa",
                "1.1.1",
                format!(
                    "<img src=\"{}\"> com alt=\"\": confirme que é decorativa (senão, descreva; se for, role=\"presentation\" deixa a intenção clara).",
                    el.attr("src").unwrap_or("")
                ),
                el.linha,
            ),
            _ => {}
        }
    }

    // links
    let links: Vec<&&Elemento> = aberturas.iter().filter(|e| e.nome == "a").collect();
    for el in &links {
        let mut texto = texto_interno(html, el);
        if texto.is_empty() {
            // alt de imagem dentro do link também nomeia o link
            let fecha = html[el.fim..].to_lowercase().find("</a").map(|f| el.fim + f).unwrap_or(html.len());
            for img in aberturas.iter().filter(|e| e.nome == "img" && e.fim > el.fim && e.fim <= fecha) {
                if let Some(alt) = img.attr("alt") {
                    if !alt.trim().is_empty() {
                        texto = alt.trim().to_string();
                    }
                }
            }
        }
        let rotulo = el
            .attr("aria-label")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| texto.clone());
        if rotulo.is_empty() {
            add(
                "link-sem-texto",
                "critica",
                "2.4.4",
                format!(
                    "Link para \"{}\" sem texto nem aria-label: quem navega por links ouve só \"link\".",
                    el.attr("href").unwrap_or("")
                ),
                el.linha,
            );
        } else if LINKS_GENERICOS.contains(&rotulo.to_lowercase().as_str()) {
            add(
                "link-generico",
                "media",
                "2.4.4",
                format!(
                    "Texto de link genérico (\"{rotulo}\"): fora de contexto, não diz para onde leva."
                ),
                el.linha,
            );
        }
    }

    // inputs e label
    let labels_for: Vec<String> = aberturas
        .iter()
        .filter(|e| e.nome == "label")
        .filter_map(|e| e.attr("for").map(|s| s.to_string()))
        .collect();
    // <label> que envolve o campo também rotula (sem precisar de for/id)
    let minusculas = html.to_lowercase();
    let intervalos_label: Vec<(usize, usize)> = aberturas
        .iter()
        .filter(|e| e.nome == "label")
        .map(|e| {
            let fecha = minusculas[e.fim..]
                .find("</label")
                .map(|f| e.fim + f)
                .unwrap_or(html.len());
            (e.fim, fecha)
        })
        .collect();
    let inputs: Vec<&&Elemento> = aberturas
        .iter()
        .filter(|e| e.nome == "input" || e.nome == "select" || e.nome == "textarea")
        .collect();
    for el in &inputs {
        let tipo = el.attr("type").unwrap_or("text").to_lowercase();
        if el.nome == "input" && ["hidden", "submit", "button", "reset", "image"].contains(&tipo.as_str()) {
            continue;
        }
        let tem_label = el
            .attr("id")
            .map(|id| labels_for.iter().any(|f| f == id))
            .unwrap_or(false)
            || intervalos_label
                .iter()
                .any(|(ini, fim)| el.fim > *ini && el.fim <= *fim);
        let tem_aria = el.attr("aria-label").map(|s| !s.trim().is_empty()).unwrap_or(false)
            || el.tem_attr("aria-labelledby");
        if !tem_label && !tem_aria {
            let dica = if el.tem_attr("placeholder") {
                " Placeholder não é label: some ao digitar e nem sempre é anunciado."
            } else {
                ""
            };
            add(
                "input-sem-label",
                "critica",
                "1.3.1",
                format!(
                    "<{} name=\"{}\"> sem <label for>, aria-label ou aria-labelledby.{dica}",
                    el.nome,
                    el.attr("name").unwrap_or("")
                ),
                el.linha,
            );
        }
    }

    // botões
    for el in aberturas.iter().filter(|e| e.nome == "button") {
        let texto = texto_interno(html, el);
        let rotulo = el
            .attr("aria-label")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or(texto);
        if rotulo.is_empty() {
            add(
                "button-sem-texto",
                "critica",
                "4.1.2",
                "Botão sem texto nem aria-label: anunciado só como \"botão\".".into(),
                el.linha,
            );
        }
    }

    // contraste de estilos inline
    let mut contrastes = Vec::new();
    for el in &aberturas {
        let Some(style) = el.attr("style") else { continue };
        let estilo = estilo_inline(style);
        let fg = estilo.get("color").and_then(|v| cor_rgb(v));
        let bg_bruto = estilo
            .get("background-color")
            .cloned()
            .or_else(|| {
                estilo.get("background").and_then(|v| {
                    v.split_whitespace().find_map(|tok| cor_rgb(tok).map(|_| tok.to_string()))
                })
            });
        let bg = bg_bruto.as_deref().and_then(cor_rgb);
        let (fg, bg, origem) = match (fg, bg) {
            (Some(f), Some(b)) => (f, b, "color + background inline".to_string()),
            (Some(f), None) => (f, (255, 255, 255), "color inline sobre fundo branco assumido".to_string()),
            _ => continue,
        };
        let grande = texto_grande(&estilo);
        let av = avaliar_contraste(fg, bg, grande);
        if !av.aa {
            add(
                "contraste-insuficiente",
                "alta",
                "1.4.3",
                format!(
                    "Contraste {} sobre {} é {}:1, abaixo do AA de {}:1 para texto {}.",
                    av.fg,
                    av.bg,
                    fmt2(av.razao),
                    fmt2(av.minimo_aa),
                    if grande { "grande" } else { "normal" }
                ),
                el.linha,
            );
        }
        contrastes.push(ContrasteAchado {
            fg: av.fg,
            bg: av.bg,
            razao: av.razao,
            grande,
            minimo_aa: av.minimo_aa,
            aa: av.aa,
            aaa: av.aaa,
            linha: el.linha,
            origem,
        });
    }

    problemas.sort_by(|a, b| {
        ordem_severidade(a.severidade)
            .cmp(&ordem_severidade(b.severidade))
            .then(a.linha.cmp(&b.linha))
            .then(a.regra.cmp(b.regra))
    });
    let contar = |s: &str| problemas.iter().filter(|p| p.severidade == s).count();
    let (criticas, altas, medias, baixas) = (
        contar("critica"),
        contar("alta"),
        contar("media"),
        contar("baixa"),
    );
    let penalidade: i32 = problemas.iter().map(|p| peso(p.severidade)).sum();
    let score = (100 - penalidade).clamp(0, 100);
    let veredito = if score >= 90 {
        "rampa suave — acesso liberado"
    } else if score >= 70 {
        "rampa transitável, com reparos pontuais"
    } else if score >= 50 {
        "rampa íngreme — vários degraus no caminho"
    } else {
        "rampa interditada — corrija as críticas primeiro"
    };
    Auditoria {
        score,
        veredito,
        problemas,
        criticas,
        altas,
        medias,
        baixas,
        titulo,
        lang,
        headings,
        imagens: imagens.len(),
        links: links.len(),
        inputs: inputs.len(),
        contrastes,
    }
}

pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

pub fn relatorio_texto(a: &Auditoria, origem: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("Origem: {origem}\n"));
    s.push_str(&format!(
        "Score: {}/100 — {}\n",
        a.score, a.veredito
    ));
    let plural = |n: usize, sing: &str, plur: &str| {
        if n == 1 { sing.to_string() } else { plur.to_string() }
    };
    s.push_str(&format!(
        "Problemas: {} ({} {}, {} {}, {} {}, {} {})\n",
        a.problemas.len(),
        a.criticas,
        plural(a.criticas, "crítica", "críticas"),
        a.altas,
        plural(a.altas, "alta", "altas"),
        a.medias,
        plural(a.medias, "média", "médias"),
        a.baixas,
        plural(a.baixas, "baixa", "baixas")
    ));
    s.push_str(&format!(
        "Inventário: {} headings, {} imagens, {} links, {} campos de formulário\n",
        a.headings.len(),
        a.imagens,
        a.links,
        a.inputs
    ));
    s.push_str(&format!(
        "Título: {} · lang: {}\n",
        a.titulo.as_deref().unwrap_or("(sem título)"),
        a.lang.as_deref().unwrap_or("(sem lang)")
    ));
    if !a.contrastes.is_empty() {
        s.push_str("Contrastes inline medidos:\n");
        for c in &a.contrastes {
            s.push_str(&format!(
                "  linha {}: {} sobre {} = {}:1 (AA {} para texto {}; {})\n",
                c.linha,
                c.fg,
                c.bg,
                fmt2(c.razao),
                if c.aa { "passa" } else { "REPROVA" },
                if c.grande { "grande" } else { "normal" },
                c.origem
            ));
        }
    }
    if a.problemas.is_empty() {
        s.push_str("Nenhum problema encontrado nas checagens estáticas. Rampa liberada!\n");
    } else {
        s.push_str("Placas táteis (problemas, do mais grave ao mais leve):\n");
        for p in &a.problemas {
            s.push_str(&format!(
                "  [{}] linha {} · {} (WCAG {}) — {}\n",
                p.severidade, p.linha, p.regra, p.criterio, p.mensagem
            ));
        }
    }
    s
}
