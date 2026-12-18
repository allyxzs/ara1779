use crate::json;
use crate::nucleo::{analyze, DEMO_JSON};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 17790;

pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1779 — Referee Decision Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#facc1533,transparent),radial-gradient(700px 420px at -10% 110%,#fb71852e,transparent),#171204;color:#f4f6f8;padding:22px}
.wrap{max-width:1080px;margin:0 auto}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4.5vw,42px);margin:0}h1 .num{color:#facc15}
.slogan{color:#c7d0d8;margin:6px 0 18px;max-width:70ch}
.langs{display:flex;gap:6px;background:#ffffff14;border:1px solid #ffffff26;border-radius:999px;padding:4px}
.langs button{border:0;background:transparent;color:#dbe4ea;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#facc15;color:#101418}
.card{background:#ffffff10;border:1px solid #ffffff24;border-radius:20px;padding:18px;backdrop-filter:blur(10px);box-shadow:0 18px 40px #00000055}
.hero svg{width:100%;height:auto;display:block}
.hero h2,.card h2{margin:0 0 12px;font-size:15px;letter-spacing:.12em;text-transform:uppercase;color:#facc15}
textarea{width:100%;min-height:190px;background:#00000055;color:#eef4f7;border:1px solid #ffffff2a;border-radius:14px;padding:12px;font-family:ui-monospace,monospace;font-size:13px}
.row{display:flex;flex-wrap:wrap;gap:10px;margin-top:12px}
.btn{border:0;border-radius:999px;padding:11px 20px;font-weight:800;cursor:pointer;background:linear-gradient(120deg,#facc15,#fb7185);color:#101418}
.btn.ghost{background:#ffffff14;color:#eef4f7;border:1px solid #ffffff2a}
input[type=range]{width:100%;accent-color:#facc15}
.readout{font-size:30px;font-weight:800;color:#facc15}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:18px 0}
.stat{background:#ffffff0d;border:1px solid #ffffff20;border-radius:16px;padding:14px}
.stat b{display:block;font-size:26px;color:#facc15;overflow-wrap:anywhere}
.stat span{color:#b9c6cf;font-size:13px}
table{width:100%;border-collapse:collapse}th,td{text-align:left;padding:9px 8px;border-bottom:1px solid #ffffff1c;overflow-wrap:anywhere}
th{color:#facc15;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.warn{background:#facc1522;border:1px solid #facc1566;border-radius:14px;padding:12px 14px;margin-top:12px}
.small{color:#aebcc6;font-size:13.5px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(260px,4fr) minmax(320px,8fr);gap:18px}@media(max-width:820px){.grid{grid-template-columns:1fr}}
</style></head><body><div class="wrap">
<header><h1><span class="num">ARA 1779</span> · <span id="t-title"></span></h1>
<nav class="langs" aria-label="language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<p class="slogan" id="t-slogan"></p>
<div class="grid">
<section class="card hero"><h2 id="t-hero"></h2><svg viewBox="0 0 340 190" role="img" aria-label="whistle and cards"><rect x="36" y="34" width="62" height="92" rx="8" fill="#facc15" transform="rotate(-8 67 80)"/><rect x="112" y="34" width="62" height="92" rx="8" fill="#ef4444" transform="rotate(7 143 80)"/><path d="M216 78 h58 l26 22 a34 34 0 1 1 -60 26 a34 34 0 0 1 -24 -48 Z" fill="#facc15"/><circle cx="262" cy="112" r="13" fill="#171204"/><rect x="206" y="66" width="34" height="18" rx="6" fill="#fb7185"/></svg>
<label class="small" id="t-slider" for="slider"></label>
<input id="slider" type="range" min="3" max="40" value="15">
<div class="readout" id="readout"></div></section>
<section class="card"><h2 id="t-input"></h2>
<textarea id="input" spellcheck="false"></textarea>
<div class="row"><button class="btn" id="analyze"></button><button class="btn ghost" id="load-demo"></button></div>
<p class="small" id="status"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 id="t-results"></h2>
<div class="cards" id="cards"></div>
<div style="overflow-x:auto"><table><thead><tr id="thead"></tr></thead><tbody id="tbody"></tbody></table></div>
<div id="warnings"></div></section>
<p class="small" id="t-limits" style="margin-top:16px"></p>
<p class="small" id="t-local"></p>
</div>
<script>
var I18N = {"en": {"title": "Referee Decision Notebook", "slogan": "Positioning, signals and match control — reviewed calmly after the whistle.", "hero": "Whistle & signal cards", "slider": "Distance to incident (m)", "limits": "Scores are a self-review heuristic from your own notes, not an official assessment and not a Laws of the Game reference. Always follow your federation's current laws, directives and assessor feedback.", "input": "Input (JSON)", "analyze": "Analyze", "load_demo": "Load demo", "results": "Results", "warnings": "Watch out", "local": "Local & private — runs only on 127.0.0.1, nothing leaves this machine.", "error": "Could not analyze: ", "ready": "Demo loaded. Press Analyze.", "col0": "Incident", "col1": "Decision", "col2": "Distance", "col3": "Position score", "card_incidents": "Incidents", "card_avg_position": "Avg position score", "card_cards_shown": "Cards shown", "card_control_index": "Match-control index", "warn_far": "An incident judged from more than 25 m — positioning, not eyesight, is the usual fix.", "warn_card_cluster": "Three or more cards in 15 minutes — review whether earlier management could have cooled the match."}, "pt": {"title": "Caderno de Decisões do Árbitro", "slogan": "Posicionamento, sinais e controle do jogo — revisados com calma depois do apito.", "hero": "Apito e cartões de sinal", "slider": "Distância do lance (m)", "limits": "As notas são uma heurística de autoavaliação a partir das suas anotações, não uma avaliação oficial nem referência das Leis do Jogo. Siga sempre as leis, diretrizes e avaliações atuais da sua federação.", "input": "Entrada (JSON)", "analyze": "Analisar", "load_demo": "Carregar demo", "results": "Resultados", "warnings": "Atenção", "local": "Local e privado — roda só em 127.0.0.1, nada sai desta máquina.", "error": "Não foi possível analisar: ", "ready": "Demo carregada. Aperte Analisar.", "col0": "Lance", "col1": "Decisão", "col2": "Distância", "col3": "Nota de posição", "card_incidents": "Lances", "card_avg_position": "Nota média de posição", "card_cards_shown": "Cartões mostrados", "card_control_index": "Índice de controle", "warn_far": "Um lance julgado a mais de 25 m — posicionamento, não visão, costuma ser a correção.", "warn_card_cluster": "Três ou mais cartões em 15 minutos — revise se uma gestão anterior poderia ter esfriado o jogo."}, "es": {"title": "Cuaderno de Decisiones del Árbitro", "slogan": "Posicionamiento, señales y control del partido — revisados con calma tras el silbato.", "hero": "Silbato y tarjetas de señal", "slider": "Distancia a la jugada (m)", "limits": "Las notas son una heurística de autoevaluación desde tus apuntes, no una evaluación oficial ni referencia de las Reglas de Juego. Sigue siempre las reglas, directrices y evaluaciones actuales de tu federación.", "input": "Entrada (JSON)", "analyze": "Analizar", "load_demo": "Cargar demo", "results": "Resultados", "warnings": "Atención", "local": "Local y privado — corre solo en 127.0.0.1, nada sale de esta máquina.", "error": "No se pudo analizar: ", "ready": "Demo cargada. Pulsa Analizar.", "col0": "Jugada", "col1": "Decisión", "col2": "Distancia", "col3": "Nota de posición", "card_incidents": "Jugadas", "card_avg_position": "Nota media de posición", "card_cards_shown": "Tarjetas mostradas", "card_control_index": "Índice de control", "warn_far": "Una jugada juzgada a más de 25 m — el posicionamiento, no la vista, suele ser la corrección.", "warn_card_cluster": "Tres o más tarjetas en 15 minutos — revisa si una gestión previa pudo enfriar el partido."}};
var DEMO = {"incidents": [{"minute": 12, "type": "foul", "decision": "free kick", "distance_m": 14, "angle_deg": 40}, {"minute": 34, "type": "foul", "decision": "yellow", "distance_m": 16, "angle_deg": 35}, {"minute": 58, "type": "handball", "decision": "penalty", "distance_m": 21, "angle_deg": 25}, {"minute": 77, "type": "dissent", "decision": "yellow", "distance_m": 9, "angle_deg": 50}, {"minute": 88, "type": "foul", "decision": "red", "distance_m": 13, "angle_deg": 45}]};
var lang = localStorage.getItem("ara1779-lang") || "en";
if (!I18N[lang]) lang = "en";
function t(k) { return I18N[lang][k] || I18N.en[k] || k; }
function esc(s) { return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;"); }
var last = null;
function render() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.title = "ARA 1779 — " + t("title");
  ["title","slogan","hero","slider","input","results","limits","local"].forEach(function(k) {
    document.getElementById("t-" + k).textContent = t(k);
  });
  document.getElementById("analyze").textContent = t("analyze");
  document.getElementById("load-demo").textContent = t("load_demo");
  document.querySelectorAll(".langs button").forEach(function(b) {
    b.classList.toggle("on", b.dataset.lang === lang);
  });
  document.getElementById("thead").innerHTML = [0,1,2,3].map(function(i) {
    return "<th>" + esc(t("col" + i)) + "</th>";
  }).join("");
  sliderOut();
  if (last) show(last);
}
function sliderOut() {
  var v = Number(document.getElementById("slider").value);
  document.getElementById("readout").textContent = ((v>=12&&v<=18?100:Math.max(0,100-Math.abs(v-15)*4)) + ' / 100 positioning');
}
function show(r) {
  last = r;
  document.getElementById("cards").innerHTML = r.cards.map(function(c) {
    return '<div class="stat"><b>' + esc(c.v) + "</b><span>" + esc(t("card_" + c.k)) + "</span></div>";
  }).join("");
  document.getElementById("tbody").innerHTML = r.rows.map(function(row) {
    return "<tr><td>" + esc(row.label) + "</td>" + row.cells.map(function(c) {
      return "<td>" + esc(c) + "</td>";
    }).join("") + "</tr>";
  }).join("");
  document.getElementById("warnings").innerHTML = (r.warnings || []).map(function(w) {
    return '<div class="warn"><b>' + esc(t("warnings")) + ":</b> " + esc(t("warn_" + w)) + "</div>";
  }).join("");
}
document.querySelectorAll(".langs button").forEach(function(b) {
  b.addEventListener("click", function() {
    lang = b.dataset.lang;
    localStorage.setItem("ara1779-lang", lang);
    render();
  });
});
document.getElementById("slider").addEventListener("input", sliderOut);
document.getElementById("load-demo").addEventListener("click", function() {
  document.getElementById("input").value = JSON.stringify(DEMO, null, 2);
  document.getElementById("status").textContent = t("ready");
});
document.getElementById("analyze").addEventListener("click", function() {
  var body;
  try { body = JSON.parse(document.getElementById("input").value); }
  catch (e) { document.getElementById("status").textContent = t("error") + e.message; return; }
  fetch("/api/analyze", {method:"POST", headers:{"Content-Type":"application/json"}, body: JSON.stringify(body)})
    .then(function(r) { return r.json().then(function(j) { if (!r.ok) throw new Error(j.error || r.status); return j; }); })
    .then(function(j) { show(j); document.getElementById("status").textContent = ""; })
    .catch(function(e) { document.getElementById("status").textContent = t("error") + e.message; });
});
document.getElementById("input").value = JSON.stringify(DEMO, null, 2);
render();
fetch("/api/demo").then(function(r) { return r.json(); }).then(show).catch(function() {});
</script></body></html>
"##;

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA_HTML.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1779\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            let input = json::parse(DEMO_JSON).expect("demo json");
            let res = analyze(&input).expect("demo analyze");
            (200, "application/json", res.to_json())
        }
        ("POST", "/api/analyze") => match json::parse(body).and_then(|v| analyze(&v)) {
            Ok(res) => (200, "application/json", res.to_json()),
            Err(e) => (
                400,
                "application/json",
                format!("{{\"error\":\"{}\"}}", json::escape(&e)),
            ),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1779 Referee Decision Notebook at http://127.0.0.1:{PORTA}");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 65536];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (code, ctype, payload) = handle(method, path, body);
        let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    }
    Ok(())
}
