//! Testes de integração do ARA 706: âncoras da demo, regras WCAG,
//! contraste (luminância/razão/AA/AAA), JSON, rotas do servidor e CLI.

use std::process::Command;

use ara706::exemplo::auditoria_demo;
use ara706::grafico::{grafico_de, grafico_svg};
use ara706::json::{auditoria_json, campo_bool, campo_string};
use ara706::nucleo::{
    auditar, avaliar_contraste, cor_hex, cor_rgb, luminancia, razao_contraste, relatorio_texto,
};
use ara706::web::{pagina, rotear};

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

fn regras(html: &str) -> Vec<&'static str> {
    auditar(html).problemas.iter().map(|p| p.regra).collect()
}

const PAGINA_BOA: &str = "<!DOCTYPE html><html lang=\"pt-BR\"><head>\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>Página acessível</title></head><body><h1>Título</h1><h2>Seção</h2>\
<img src=\"mapa.png\" alt=\"Mapa do térreo\">\
<a href=\"/rampa\">Como chegar pela rampa</a>\
<label for=\"nome\">Nome</label><input id=\"nome\" name=\"nome\">\
<button>Enviar</button>\
<p style=\"color:#1a5c2e;background-color:#ffffff\">Texto legível.</p>\
</body></html>";

#[test]
fn demo_ancoras() {
    let a = auditoria_demo();
    assert_eq!(a.score, 43);
    assert_eq!(a.problemas.len(), 14);
    assert_eq!((a.criticas, a.altas, a.medias, a.baixas), (5, 5, 3, 1));
    assert_eq!(a.titulo.as_deref(), Some("Prefeitura — Atendimento ao cidadão"));
    assert_eq!(a.lang, None);
    assert_eq!(a.headings.len(), 3);
    assert_eq!((a.imagens, a.links, a.inputs), (3, 3, 2));
    assert_eq!(a.contrastes.len(), 3);
    assert!(perto(a.contrastes[0].razao, 2.85) && !a.contrastes[0].aa);
    assert!(perto(a.contrastes[1].razao, 4.48) && !a.contrastes[1].aa);
    assert!(perto(a.contrastes[2].razao, 8.03) && a.contrastes[2].aa && a.contrastes[2].grande);
}

#[test]
fn demo_relatorio_contem_valores() {
    let r = relatorio_texto(&auditoria_demo(), "exemplo/pagina.html");
    assert!(r.contains("Score: 43/100"));
    assert!(r.contains("14 (5 críticas, 5 altas, 3 médias, 1 baixa)"));
    assert!(r.contains("#999999 sobre #ffffff = 2,85:1"));
    assert!(r.contains("sem-lang (WCAG 3.1.1)"));
}

#[test]
fn pagina_boa_sem_problemas() {
    let a = auditar(PAGINA_BOA);
    assert_eq!(a.problemas.len(), 0, "{:?}", a.problemas);
    assert_eq!(a.score, 100);
}

#[test]
fn regras_estruturais() {
    let r = regras("<html><head></head><body><h2>Sem h1</h2><h4>Salto</h4></body></html>");
    assert!(r.contains(&"sem-doctype"));
    assert!(r.contains(&"sem-lang"));
    assert!(r.contains(&"sem-title"));
    assert!(r.contains(&"sem-viewport"));
    assert!(r.contains(&"sem-h1"));
    assert!(r.contains(&"salto-de-heading"));
}

#[test]
fn viewport_que_bloqueia_zoom() {
    let r = regras(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title>\
         <meta name=\"viewport\" content=\"width=device-width, maximum-scale=1\"></head>\
         <body><h1>x</h1></body></html>",
    );
    assert!(r.contains(&"viewport-sem-zoom"));
}

#[test]
fn imagens_alt() {
    let r = regras(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title></head><body><h1>x</h1>\
         <img src=\"a.jpg\"><img src=\"b.jpg\" alt=\"\">\
         <img src=\"c.jpg\" alt=\"\" role=\"presentation\">\
         <img src=\"d.jpg\" alt=\"Foto da fachada\"></body></html>",
    );
    assert_eq!(r.iter().filter(|x| **x == "img-sem-alt").count(), 1);
    assert_eq!(r.iter().filter(|x| **x == "img-alt-vazio").count(), 1);
}

#[test]
fn links_e_botoes() {
    let r = regras(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title></head><body><h1>x</h1>\
         <a href=\"/a\">clique aqui</a><a href=\"/b\"></a>\
         <a href=\"/c\" aria-label=\"Horários\"></a>\
         <a href=\"/d\"><img src=\"i.png\" alt=\"Mapa\"></a>\
         <button></button><button aria-label=\"Fechar\"></button></body></html>",
    );
    assert_eq!(r.iter().filter(|x| **x == "link-generico").count(), 1);
    assert_eq!(r.iter().filter(|x| **x == "link-sem-texto").count(), 1);
    assert_eq!(r.iter().filter(|x| **x == "button-sem-texto").count(), 1);
}

#[test]
fn inputs_label() {
    let r = regras(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title></head><body><h1>x</h1>\
         <input name=\"a\" placeholder=\"Nome\">\
         <label for=\"b\">E-mail</label><input id=\"b\" name=\"b\">\
         <input name=\"c\" aria-label=\"Busca\">\
         <input type=\"hidden\" name=\"d\"><input type=\"submit\" value=\"Ir\">\
         <label>Envolvido <input name=\"f\"></label>         <select name=\"e\"></select></body></html>",
    );
    assert_eq!(r.iter().filter(|x| **x == "input-sem-label").count(), 2);
}

#[test]
fn tabindex_e_id_duplicado() {
    let r = regras(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title></head><body><h1>x</h1>\
         <div id=\"aviso\" tabindex=\"2\">a</div><div id=\"aviso\" tabindex=\"0\">b</div>\
         <div tabindex=\"-1\">c</div></body></html>",
    );
    assert_eq!(r.iter().filter(|x| **x == "tabindex-positivo").count(), 1);
    assert_eq!(r.iter().filter(|x| **x == "id-duplicado").count(), 1);
}

#[test]
fn contraste_matematica_wcag() {
    assert!(perto(luminancia((255, 255, 255)), 1.0));
    assert!(perto(luminancia((0, 0, 0)), 0.0));
    assert!(perto(razao_contraste((0, 0, 0), (255, 255, 255)), 21.0));
    assert!(perto(razao_contraste((255, 255, 255), (255, 255, 255)), 1.0));
    // simetria
    assert!(perto(
        razao_contraste((153, 153, 153), (255, 255, 255)),
        razao_contraste((255, 255, 255), (153, 153, 153))
    ));
    let cinza = avaliar_contraste((119, 119, 119), (255, 255, 255), false);
    assert!(perto(cinza.razao, 4.48) && !cinza.aa);
    let cinza_grande = avaliar_contraste((119, 119, 119), (255, 255, 255), true);
    assert!(cinza_grande.aa && !cinza_grande.aaa);
    let verde = avaliar_contraste((26, 92, 46), (255, 255, 255), false);
    assert!(perto(verde.razao, 8.03) && verde.aa && verde.aaa);
}

#[test]
fn cores_parse() {
    assert_eq!(cor_rgb("#999"), Some((153, 153, 153)));
    assert_eq!(cor_rgb("#1A5C2E"), Some((26, 92, 46)));
    assert_eq!(cor_rgb("rgb(26, 92, 46)"), Some((26, 92, 46)));
    assert_eq!(cor_rgb("white"), Some((255, 255, 255)));
    assert_eq!(cor_rgb("banana"), None);
    assert_eq!(cor_rgb("#12"), None);
    assert_eq!(cor_hex((26, 92, 46)), "#1a5c2e");
}

#[test]
fn contraste_inline_texto_grande() {
    // #777 (4,48) reprova no normal, passa como grande (20px negrito)
    let a = auditar(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><title>t</title></head><body><h1>x</h1>\
         <p style=\"color:#777777;background:#ffffff;font-size:20px;font-weight:bold\">a</p>\
         <p style=\"color:#777777\">b</p></body></html>",
    );
    assert_eq!(a.contrastes.len(), 2);
    assert!(a.contrastes[0].grande && a.contrastes[0].aa);
    assert!(!a.contrastes[1].aa);
    assert!(a.contrastes[1].origem.contains("branco assumido"));
    assert_eq!(
        a.problemas
            .iter()
            .filter(|p| p.regra == "contraste-insuficiente")
            .count(),
        1
    );
}

#[test]
fn score_penalidades() {
    // uma crítica (img sem alt) numa página boa: 100 - 6 = 94
    let html = PAGINA_BOA.replace(" alt=\"Mapa do térreo\"", "");
    assert_eq!(auditar(&html).score, 94);
}

#[test]
fn json_da_demo_e_campos() {
    let j = auditoria_json(&auditoria_demo());
    assert!(j.contains("\"score\":43"));
    assert!(j.contains("\"criticas\":5"));
    assert!(j.contains("\"regra\":\"sem-lang\""));
    assert_eq!(
        campo_string("{\"html\":\"<p>oi\\n\\u00e7</p>\"}", "html").as_deref(),
        Some("<p>oi\nç</p>")
    );
    assert_eq!(campo_bool("{\"grande\":true}", "grande"), Some(true));
    assert_eq!(campo_string("{}", "html"), None);
}

#[test]
fn rotas_do_servidor() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"status\":\"ok\"") && corpo.contains("7060"));
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"score\":43"));
    let (status, _, corpo) = rotear(
        "POST",
        "/api/auditar",
        "{\"html\":\"<html><body><h1>x</h1><img src='a.jpg'></body></html>\"}",
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("img-sem-alt"));
    // HTML puro no corpo também funciona
    let (status, _, _) = rotear("POST", "/api/auditar", PAGINA_BOA);
    assert_eq!(status, 200);
    let (status, _, corpo) = rotear(
        "POST",
        "/api/contraste",
        "{\"fg\":\"#999999\",\"bg\":\"#ffffff\",\"grande\":false}",
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("\"razao\":2.85") && corpo.contains("\"aa\":false"));
    assert_eq!(rotear("POST", "/api/contraste", "{}").0, 400);
    assert_eq!(rotear("POST", "/api/auditar", "{\"outro\":1}").0, 400);
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}

#[test]
fn pagina_e_rampa_offline() {
    let p = pagina();
    assert!(p.contains("Auditor de Acessibilidade"));
    assert!(p.contains("corrimao") && p.contains("tatil") && p.contains("placa"));
    assert!(p.contains("/api/demo") && p.contains("/api/auditar") && p.contains("/api/contraste"));
    assert!(!p.contains("http://") && !p.contains("https://cdn"));
    assert!(p.contains("lang=\"pt-BR\""));
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert_eq!(grafico_svg(), grafico_de(&auditoria_demo()));
    let g = grafico_svg();
    assert!(g.contains("score 43/100"));
    assert!(g.contains("2,85:1"));
    assert!(g.starts_with("<svg"));
}

#[test]
fn cli_demo_contraste_e_versao() {
    let bin = env!("CARGO_BIN_EXE_ara706");
    let demo = Command::new(bin).arg("demo").output().unwrap();
    assert!(demo.status.success());
    let texto = String::from_utf8_lossy(&demo.stdout);
    assert!(texto.contains("Score: 43/100"));
    let versao = Command::new(bin).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&versao.stdout).contains("ara706 1.0.0"));
    let ajuda = Command::new(bin).arg("--help").output().unwrap();
    assert!(String::from_utf8_lossy(&ajuda.stdout).contains("auditar"));
    // contraste reprovado sai com código 1; aprovado, 0
    let ruim = Command::new(bin)
        .args(["contraste", "#999999", "#ffffff"])
        .output()
        .unwrap();
    assert_eq!(ruim.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&ruim.stdout).contains("2,85:1"));
    let bom = Command::new(bin)
        .args(["contraste", "#1a5c2e", "#ffffff"])
        .output()
        .unwrap();
    assert!(bom.status.success());
}
