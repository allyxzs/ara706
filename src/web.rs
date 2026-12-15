//! Servidor web local (só 127.0.0.1) e a página-objeto: a rampa com
//! corrimão e placas táteis de um prédio público. Sem CDN, sem fonte
//! externa — HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{auditoria_demo, PAGINA_DEMO};
use crate::json::{auditoria_json, campo_bool, campo_string, contraste_json};
use crate::nucleo::{auditar, avaliar_contraste, cor_rgb};

pub const PORTA_PADRAO: u16 = 7060;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 706 · Auditor de Acessibilidade — rampa em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let mut linhas = texto.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!(
                "{{\"status\":\"ok\",\"agente\":\"ara706\",\"nome\":\"Auditor de Acessibilidade\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => (200, JSON, auditoria_json(&auditoria_demo())),
        ("POST", "/api/auditar") => {
            let html = if corpo.trim_start().starts_with('{') {
                match campo_string(corpo, "html") {
                    Some(h) => h,
                    None => {
                        return (
                            400,
                            JSON,
                            "{\"erro\":\"envie {\\\"html\\\": \\\"...\\\"} ou o HTML puro no corpo\"}"
                                .to_string(),
                        )
                    }
                }
            } else {
                corpo.to_string()
            };
            if html.trim().is_empty() {
                return (400, JSON, "{\"erro\":\"HTML vazio\"}".to_string());
            }
            (200, JSON, auditoria_json(&auditar(&html)))
        }
        ("POST", "/api/contraste") => {
            let fg = campo_string(corpo, "fg").and_then(|s| cor_rgb(&s));
            let bg = campo_string(corpo, "bg").and_then(|s| cor_rgb(&s));
            let grande = campo_bool(corpo, "grande").unwrap_or(false);
            match (fg, bg) {
                (Some(f), Some(b)) => (200, JSON, contraste_json(&avaliar_contraste(f, b, grande))),
                _ => (
                    400,
                    JSON,
                    "{\"erro\":\"envie {\\\"fg\\\":\\\"#999999\\\",\\\"bg\\\":\\\"#ffffff\\\",\\\"grande\\\":false}\"}"
                        .to_string(),
                ),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/auditar")
        | (_, "/api/contraste") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__PAGINA_DEMO__", &escapar_textarea(PAGINA_DEMO))
}

fn escapar_textarea(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 706 · Auditor de Acessibilidade — a rampa do prédio público</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, 'Times New Roman', serif; color:#24382b;
         background: linear-gradient(#bcd3e2 0 340px, #9aa583 340px 100%); }
  /* ---------- a cena: fachada, rampa, corrimão ---------- */
  .cena { position:relative; height:430px; overflow:hidden;
          background: linear-gradient(#a8c6dc, #d9e6ee 70%, #cbbfa3 70.2%, #b3a583); }
  .fachada { position:absolute; right:0; top:26px; width:300px; height:404px;
             background: repeating-linear-gradient(#cfc6ae 0 46px, #c2b79c 46px 48px);
             border-left:4px solid #8a7f63; box-shadow:-14px 0 24px rgba(60,50,30,.25); }
  .janelas { display:grid; grid-template-columns:repeat(3,58px); gap:16px 20px;
             padding:26px 0 0 34px; }
  .janelas i { display:block; height:62px; background:linear-gradient(160deg,#93a7b4,#667985);
               border:3px solid #5d6a73; box-shadow: inset 0 0 0 3px #cfc6ae; }
  .porta { position:absolute; right:118px; bottom:0; width:74px; height:128px;
           background:linear-gradient(#46694f,#33503c); border:4px solid #24382b;
           border-bottom:none; }
  .porta::after { content:""; position:absolute; right:10px; top:60px; width:10px; height:10px;
                  border-radius:50%; background:#e3b505; }
  .placa-porta { position:absolute; right:104px; bottom:140px; width:102px; padding:6px 4px;
                 background:#fdfaf2; border:2px solid #33566e; text-align:center;
                 font-size:12px; letter-spacing:.14em; color:#33566e; }
  /* a rampa em si: laje inclinada com piso tátil */
  .rampa { position:absolute; left:-20px; bottom:0; width:calc(100% - 150px); height:210px;
           background: repeating-linear-gradient(90deg,#a89f8d 0 54px,#9d927c 54px 56px),
                       linear-gradient(#b5ab96,#8f846c);
           clip-path: polygon(0 62%, 100% 8%, 100% 100%, 0 100%); }
  .tatil { position:absolute; left:2%; bottom:52px; width:74%; height:26px;
           transform: rotate(-6.4deg); transform-origin:left center;
           background-image: radial-gradient(circle at 9px 9px, #f2c41c 5px, #a98300 6px, transparent 7px);
           background-size:26px 18px; opacity:.95; }
  .corrimao, .corrimao-baixo { position:absolute; left:1%; width:76%; height:8px;
           background:linear-gradient(#5b7f97,#33566e); border-radius:4px;
           transform: rotate(-6.4deg); transform-origin:left center;
           box-shadow:0 3px 4px rgba(30,40,50,.35); }
  .corrimao { bottom:168px; }
  .corrimao-baixo { bottom:132px; height:6px; }
  .montantes i { position:absolute; width:6px; background:#33566e; }
  .letreiro { position:absolute; left:34px; top:30px; max-width:520px; padding:18px 24px 14px;
              background:#fdfaf2; border:3px solid #33566e; border-radius:8px;
              box-shadow:0 6px 14px rgba(40,50,60,.25); }
  .letreiro h1 { margin:0; font-size:30px; line-height:1.15; }
  .letreiro h1 small { display:block; font-size:14px; letter-spacing:.22em; color:#33566e;
                       text-transform:uppercase; margin-bottom:4px; }
  .letreiro p { margin:8px 0 2px; font-size:16px; font-style:italic; }
  .score-placa { position:absolute; left:40px; bottom:196px; width:150px; padding:10px 0 8px;
                 background:#33566e; color:#fdfaf2; text-align:center; border-radius:8px;
                 border:3px solid #fdfaf2; box-shadow:0 5px 10px rgba(30,40,50,.4);
                 transform:rotate(-3deg); }
  .score-placa b { font-size:44px; display:block; line-height:1; }
  .score-placa span { font-size:12px; letter-spacing:.18em; text-transform:uppercase; }
  .veredito { position:absolute; left:206px; bottom:214px; max-width:330px; font-size:17px;
              font-style:italic; background:rgba(253,250,242,.88); padding:6px 12px;
              border-left:5px solid #e3b505; }
  /* ---------- caminho tátil com as placas ---------- */
  main { position:relative; max-width:980px; margin:0 auto; padding:34px 24px 60px 92px; }
  main::before { content:""; position:absolute; left:34px; top:0; bottom:0; width:26px;
                 background-image: radial-gradient(circle at 9px 9px, #f2c41c 5px, #a98300 6px, transparent 7px);
                 background-size:18px 26px; opacity:.8; }
  h2 { font-size:23px; margin:30px 0 10px; }
  .resumo { font-size:17px; }
  .resumo b.critica { color:#b3392e; } .resumo b.alta { color:#c96a1e; }
  .resumo b.media { color:#9a7d10; } .resumo b.baixa { color:#5b7a99; }
  .placas { display:flex; flex-direction:column; gap:12px; }
  .placa { display:flex; gap:16px; align-items:flex-start; padding:12px 18px 12px 14px;
           background:linear-gradient(100deg,#f4efe0,#e9e1cb); border:2px solid #8a7f63;
           border-radius:6px; box-shadow: inset 0 1px 0 #fff, 0 3px 6px rgba(60,50,30,.18); }
  .placa .braille { flex:0 0 auto; display:grid; grid-template-columns:repeat(2,11px);
                    gap:5px; padding:8px; background:#33566e; border-radius:5px; }
  .placa .braille i { width:11px; height:11px; border-radius:50%;
                      background:rgba(253,250,242,.22); box-shadow:inset 0 1px 2px rgba(0,0,0,.5); }
  .placa .braille i.on { background:#fdfaf2; box-shadow:0 1px 2px rgba(0,0,0,.45); }
  .placa h3 { margin:2px 0 4px; font-size:17px; }
  .placa h3 .sev { text-transform:uppercase; letter-spacing:.12em; font-size:12px;
                   padding:2px 8px; border-radius:10px; color:#fdfaf2; vertical-align:2px; }
  .sev-critica { background:#b3392e; } .sev-alta { background:#d97b29; }
  .sev-media { background:#c9a227; } .sev-baixa { background:#5b7a99; }
  .placa p { margin:0; font-size:15.5px; line-height:1.45; }
  .placa .meta { font-size:13px; color:#5d6a5f; font-style:italic; }
  .contrastes { display:flex; flex-wrap:wrap; gap:12px; }
  .amostra { border:2px solid #8a7f63; border-radius:6px; padding:10px 14px; min-width:210px;
             font-size:15px; }
  .amostra b { font-size:20px; }
  .ok { color:#2e7d46; } .falha { color:#b3392e; }
  /* prancheta do fiscal */
  .prancheta { background:#8a6b45; border-radius:10px; padding:26px 18px 18px; position:relative;
               box-shadow:0 8px 18px rgba(50,38,20,.35); }
  .prancheta::before { content:""; position:absolute; top:-12px; left:50%; transform:translateX(-50%);
                       width:130px; height:30px; background:linear-gradient(#c8ccd0,#8f979e);
                       border-radius:8px; border:2px solid #6d757c; }
  .prancheta textarea { width:100%; height:230px; font-family:ui-monospace,Menlo,Consolas,monospace;
                        font-size:13px; padding:14px; border:none; border-radius:4px;
                        background:repeating-linear-gradient(#fdfaf2 0 21px,#e7eef4 21px 22px);
                        color:#24382b; }
  button { font-family:inherit; font-size:17px; cursor:pointer; border-radius:6px;
           padding:10px 22px; border:2px solid #24382b; background:#3d5a45; color:#fdfaf2; }
  button:hover { background:#2e4636; }
  .acoes { display:flex; gap:14px; align-items:center; margin-top:14px; flex-wrap:wrap; }
  .medidor { background:linear-gradient(100deg,#f4efe0,#e9e1cb); border:2px solid #8a7f63;
             border-radius:6px; padding:16px 20px; display:flex; gap:20px; flex-wrap:wrap;
             align-items:end; }
  .medidor label { font-size:14px; display:block; margin-bottom:4px; }
  .medidor input[type=color] { width:74px; height:40px; border:2px solid #8a7f63;
                               background:#fdfaf2; cursor:pointer; }
  .medidor .resultado { font-size:18px; }
  footer { text-align:center; padding:0 20px 34px; font-style:italic; color:#3c4a3e; }
  @media (max-width:760px){ .letreiro{max-width:88vw} .veredito{display:none}
    .fachada{width:190px} main{padding-left:64px} }
</style>
</head>
<body>
<section class="cena" aria-label="Fachada de prédio público com rampa de acesso, corrimão duplo e piso tátil amarelo">
  <div class="fachada"><div class="janelas">
    <i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i>
  </div></div>
  <div class="placa-porta">ENTRADA<br>ACESSÍVEL ♿</div>
  <div class="porta"></div>
  <div class="rampa"></div>
  <div class="tatil"></div>
  <div class="corrimao"></div>
  <div class="corrimao-baixo"></div>
  <div class="letreiro">
    <h1><small>ARA 706</small>Auditor de Acessibilidade</h1>
    <p>WCAG página por página: suba a rampa e leia as placas táteis — cada
       problema é um degrau que alguém não consegue vencer.</p>
  </div>
  <div class="score-placa"><span>score</span><b id="score">…</b><span>de 100</span></div>
  <p class="veredito" id="veredito">inspecionando a rampa da demonstração…</p>
</section>

<main>
  <h2>Placas táteis da inspeção</h2>
  <p class="resumo" id="resumo">Carregando a auditoria da página de demonstração…</p>
  <div class="placas" id="placas"></div>

  <h2>Régua de contraste (estilos inline medidos)</h2>
  <div class="contrastes" id="contrastes"></div>

  <h2>Prancheta do fiscal — audite o seu HTML</h2>
  <div class="prancheta">
    <label for="html" style="position:absolute;left:-9999px">HTML para auditar</label>
    <textarea id="html" spellcheck="false">__PAGINA_DEMO__</textarea>
  </div>
  <div class="acoes">
    <button id="auditar" type="button">Inspecionar esta página</button>
    <span id="aviso" role="status"></span>
  </div>

  <h2>Medidor de contraste avulso</h2>
  <div class="medidor">
    <div><label for="fg">Cor do texto</label><input type="color" id="fg" value="#999999"></div>
    <div><label for="bg">Cor do fundo</label><input type="color" id="bg" value="#ffffff"></div>
    <label style="font-size:15px"><input type="checkbox" id="grande"> texto grande (≥ 24px, ou 18,66px negrito)</label>
    <button id="medir" type="button">Medir</button>
    <p class="resultado" id="resultado-contraste" role="status">AA pede 4,5:1 no texto normal e 3,0:1 no grande.</p>
  </div>
</main>
<footer>ARA 706 roda só na sua máquina (127.0.0.1:7060) — nenhum HTML sai daqui.
  Checagens estáticas WCAG 2.1; o teste com leitor de tela continua insubstituível.</footer>

<script>
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c =>
  ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
// padrão de pontos "braille" por severidade (6 pontos, leitura tátil da placa)
const PONTOS = { critica:[1,1,1,1,1,1], alta:[1,1,1,1,0,0],
                 media:[1,1,0,0,0,0], baixa:[1,0,0,0,0,0] };
function renderizar(a) {
  $('score').textContent = a.score;
  $('veredito').textContent = a.veredito;
  $('resumo').innerHTML =
    '<b>' + a.total_problemas + ' problemas</b> — ' +
    '<b class="critica">' + a.criticas + ' críticas</b>, ' +
    '<b class="alta">' + a.altas + ' altas</b>, ' +
    '<b class="media">' + a.medias + ' médias</b>, ' +
    '<b class="baixa">' + a.baixas + ' baixas</b> · ' +
    a.headings.length + ' headings, ' + a.imagens + ' imagens, ' +
    a.links + ' links, ' + a.inputs + ' campos · título: ' +
    esc(a.titulo || '(sem título)') + ' · lang: ' + esc(a.lang || '(sem lang)');
  $('placas').innerHTML = a.problemas.length ? a.problemas.map(p =>
    '<article class="placa"><div class="braille" aria-hidden="true">' +
    PONTOS[p.severidade].map(on => '<i class="' + (on ? 'on' : '') + '"></i>').join('') +
    '</div><div><h3><span class="sev sev-' + p.severidade + '">' + p.severidade +
    '</span> ' + esc(p.regra) + '</h3><p>' + esc(p.mensagem) + '</p>' +
    '<p class="meta">linha ' + p.linha + ' · critério WCAG ' + esc(p.criterio) +
    '</p></div></article>').join('')
    : '<article class="placa"><div><h3>Nenhum problema</h3><p>Rampa liberada nas ' +
      'checagens estáticas. Teste também com leitor de tela.</p></div></article>';
  $('contrastes').innerHTML = a.contrastes.length ? a.contrastes.map(c =>
    '<div class="amostra" style="background:' + c.bg + ';color:' + c.fg + '">' +
    '<b>' + c.razao.toFixed(2).replace('.', ',') + ':1</b> ' +
    '<span class="' + (c.aa ? 'ok' : 'falha') + '">' + (c.aa ? 'AA ✓' : 'AA ✗') +
    '</span><br>' + c.fg + ' sobre ' + c.bg + ' · texto ' +
    (c.grande ? 'grande' : 'normal') + ' · linha ' + c.linha + '</div>').join('')
    : '<p>Nenhum estilo inline com color encontrado nesta página.</p>';
}
fetch('/api/demo').then(r => r.json()).then(renderizar)
  .catch(() => { $('resumo').textContent = 'Não consegui falar com a API local.'; });
$('auditar').addEventListener('click', () => {
  $('aviso').textContent = 'inspecionando…';
  fetch('/api/auditar', { method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ html: $('html').value }) })
    .then(r => r.json()).then(a => {
      if (a.erro) { $('aviso').textContent = a.erro; return; }
      $('aviso').textContent = 'inspeção concluída: score ' + a.score + '/100.';
      renderizar(a);
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }).catch(() => { $('aviso').textContent = 'Falha ao chamar a API local.'; });
});
$('medir').addEventListener('click', () => {
  fetch('/api/contraste', { method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ fg: $('fg').value, bg: $('bg').value,
                           grande: $('grande').checked }) })
    .then(r => r.json()).then(c => {
      $('resultado-contraste').innerHTML =
        '<b>' + c.razao.toFixed(2).replace('.', ',') + ':1</b> — AA ' +
        (c.aa ? '<span class="ok">passa ✓</span>' : '<span class="falha">reprova ✗</span>') +
        ' (mínimo ' + c.minimo_aa.toFixed(1).replace('.', ',') + ':1), AAA ' +
        (c.aaa ? '<span class="ok">passa ✓</span>' : '<span class="falha">reprova ✗</span>') +
        ' (mínimo ' + c.minimo_aaa.toFixed(1).replace('.', ',') + ':1).';
    });
});
</script>
</body>
</html>
"##;
