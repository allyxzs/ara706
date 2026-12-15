//! CLI do ARA 706 · Auditor de Acessibilidade:
//! demo, auditar, contraste, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara706::exemplo::auditoria_demo;
use ara706::grafico::grafico_svg;
use ara706::json::{auditoria_json, contraste_json};
use ara706::nucleo::{auditar, avaliar_contraste, cor_rgb, fmt2, relatorio_texto};
use ara706::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 706 · Auditor de Acessibilidade — cada problema é um degrau na rampa
Auditoria WCAG 2.1 de páginas HTML, 100% local: lang, título, headings,
alt, links, labels, botões, tabindex, ids, viewport e contraste de cor.

Uso:
  ara706 demo                          audita a página de demonstração embutida
  ara706 auditar <arquivo.html>        audita um arquivo HTML local
  ara706 auditar <arquivo.html> --json relatório em JSON
  ara706 contraste <#fg> <#bg>         razão de contraste WCAG entre duas cores
  ara706 contraste <#fg> <#bg> --grande  avalia como texto grande (AA 3.0:1)
  ara706 grafico [caminho]             gera o SVG da rampa (padrão: assets/grafico.svg)
  ara706 serve [porta]                 rampa interativa em http://127.0.0.1:7060/
  ara706 --version                     versão
  ara706 --help                        esta ajuda

Exemplos:
  ara706 auditar exemplo/pagina.html
  ara706 contraste '#999999' '#ffffff'
  ara706 contraste '#777777' '#ffffff' --grande

`auditar` sai com código 1 se houver problema crítico (útil em CI local).
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let a = auditoria_demo();
            println!("ARA 706 · Auditor de Acessibilidade — inspeção de demonstração");
            print!("{}", relatorio_texto(&a, "exemplo/pagina.html (embutida)"));
            ExitCode::SUCCESS
        }
        "auditar" => auditar_cli(&args[1..]),
        "contraste" => contraste_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico da rampa escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara706 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn auditar_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara706 auditar <arquivo.html> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    match std::fs::read_to_string(caminho) {
        Ok(html) => {
            let a = auditar(&html);
            if json {
                println!("{}", auditoria_json(&a));
            } else {
                println!("ARA 706 · Auditor de Acessibilidade");
                print!("{}", relatorio_texto(&a, caminho));
            }
            if a.criticas > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn contraste_cli(args: &[String]) -> ExitCode {
    let grande = args.iter().any(|a| a == "--grande");
    let json = args.iter().any(|a| a == "--json");
    let cores: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if cores.len() != 2 {
        eprintln!("uso: ara706 contraste <#fg> <#bg> [--grande] [--json]");
        return ExitCode::FAILURE;
    }
    match (cor_rgb(cores[0]), cor_rgb(cores[1])) {
        (Some(fg), Some(bg)) => {
            let c = avaliar_contraste(fg, bg, grande);
            if json {
                println!("{}", contraste_json(&c));
            } else {
                println!(
                    "Contraste {} sobre {}: {}:1 (texto {})",
                    c.fg,
                    c.bg,
                    fmt2(c.razao),
                    if grande { "grande" } else { "normal" }
                );
                println!(
                    "  AA  (mínimo {}:1): {}",
                    fmt2(c.minimo_aa),
                    if c.aa { "passa ✓" } else { "REPROVA ✗" }
                );
                println!(
                    "  AAA (mínimo {}:1): {}",
                    fmt2(c.minimo_aaa),
                    if c.aaa { "passa ✓" } else { "REPROVA ✗" }
                );
            }
            if c.aa {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!(
                "cor não reconhecida: use #rgb, #rrggbb, rgb(r,g,b) ou nome básico (black, white…)"
            );
            ExitCode::FAILURE
        }
    }
}
