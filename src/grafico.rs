//! grafico.svg gerado pelo próprio código: a rampa da demo com os degraus
//! de severidade e a régua de contraste AA. Determinístico byte a byte.

use crate::exemplo::auditoria_demo;
use crate::nucleo::Auditoria;

pub fn grafico_svg() -> String {
    grafico_de(&auditoria_demo())
}

pub fn grafico_de(a: &Auditoria) -> String {
    // barras de severidade como degraus subindo a rampa
    let barras = [
        ("críticas", a.criticas, "#b3392e"),
        ("altas", a.altas, "#d97b29"),
        ("médias", a.medias, "#c9a227"),
        ("baixas", a.baixas, "#5b7a99"),
    ];
    let maximo = barras.iter().map(|b| b.1).max().unwrap_or(1).max(1) as f64;
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    svg.push_str("<rect width=\"820\" height=\"460\" fill=\"#e8e2d4\"/>\n");
    // fachada do prédio público
    svg.push_str("<rect x=\"560\" y=\"40\" width=\"220\" height=\"330\" fill=\"#cfc6ae\" stroke=\"#8a7f63\" stroke-width=\"2\"/>\n");
    for linha in 0..4 {
        for coluna in 0..3 {
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"44\" height=\"52\" fill=\"#7d8b96\" stroke=\"#5d6a73\"/>\n",
                585 + coluna * 62,
                65 + linha * 72
            ));
        }
    }
    // porta no topo da rampa
    svg.push_str("<rect x=\"640\" y=\"268\" width=\"62\" height=\"102\" fill=\"#3d5a45\" stroke=\"#24382b\" stroke-width=\"2\"/>\n");
    // rampa: do canto inferior esquerdo até a porta
    svg.push_str("<polygon points=\"40,398 642,298 642,370 40,430\" fill=\"#a89f8d\" stroke=\"#6f6450\" stroke-width=\"2\"/>\n");
    // piso tátil amarelo acompanhando a rampa
    for i in 0..22 {
        let t = i as f64 / 21.0;
        let x = 70.0 + t * 540.0;
        let y = 402.0 - t * 92.0;
        svg.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"#e3b505\" stroke=\"#a98300\"/>\n"
        ));
    }
    // corrimão duplo
    svg.push_str("<line x1=\"40\" y1=\"330\" x2=\"642\" y2=\"230\" stroke=\"#33566e\" stroke-width=\"7\" stroke-linecap=\"round\"/>\n");
    svg.push_str("<line x1=\"40\" y1=\"358\" x2=\"642\" y2=\"258\" stroke=\"#33566e\" stroke-width=\"5\" stroke-linecap=\"round\"/>\n");
    for i in 0..7 {
        let t = i as f64 / 6.0;
        let x = 55.0 + t * 565.0;
        let topo = 328.0 - t * 94.0;
        let base = 396.0 - t * 94.0;
        svg.push_str(&format!(
            "<line x1=\"{x:.1}\" y1=\"{topo:.1}\" x2=\"{x:.1}\" y2=\"{base:.1}\" stroke=\"#33566e\" stroke-width=\"4\"/>\n"
        ));
    }
    // título e score na placa
    svg.push_str("<rect x=\"40\" y=\"34\" width=\"430\" height=\"86\" rx=\"8\" fill=\"#fdfaf2\" stroke=\"#33566e\" stroke-width=\"3\"/>\n");
    svg.push_str("<text x=\"60\" y=\"68\" font-family=\"Georgia, serif\" font-size=\"24\" fill=\"#24382b\">ARA 706 · Auditor de Acessibilidade</text>\n");
    svg.push_str(&format!(
        "<text x=\"60\" y=\"100\" font-family=\"Georgia, serif\" font-size=\"19\" fill=\"#33566e\">demo: score {}/100 — {} problemas</text>\n",
        a.score,
        a.problemas.len()
    ));
    // degraus de severidade
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let x = 70 + i * 118;
        let altura = 26.0 + (*valor as f64 / maximo) * 74.0;
        let y = 300.0 - altura;
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y:.1}\" width=\"86\" height=\"{altura:.1}\" fill=\"{cor}\" stroke=\"#4a4232\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"26\" fill=\"#fdfaf2\">{}</text>\n",
            x + 43,
            y + 34.0,
            valor
        ));
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"322\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"16\" fill=\"#24382b\">{}</text>\n",
            x + 43,
            rotulo
        ));
    }
    // régua de contraste: razões medidas contra a linha AA 4.5
    svg.push_str("<text x=\"40\" y=\"452\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"#24382b\">contrastes inline da demo:</text>\n");
    for (i, c) in a.contrastes.iter().enumerate() {
        let x = 255 + i * 185;
        let cor = if c.aa { "#2e7d46" } else { "#b3392e" };
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"436\" width=\"26\" height=\"16\" fill=\"{}\" stroke=\"#4a4232\"/>\n",
            c.fg
        ));
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"449\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"{}\">{}:1 {}</text>\n",
            x + 32,
            cor,
            format!("{:.2}", c.razao).replace('.', ","),
            if c.aa { "AA ✓" } else { "AA ✗" }
        ));
    }
    svg.push_str("</svg>\n");
    svg
}
