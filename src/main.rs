use ara1779::grafico::grafico_svg;
use ara1779::json;
use ara1779::nucleo::{analyze, Result_, DEMO_JSON};
use ara1779::web::serve;
use std::process::exit;

fn print_result(res: &Result_) {
    for c in &res.cards {
        println!("{}: {}", c.k, c.v);
    }
    for r in &res.rows {
        println!("- {} | {}", r.label, r.cells.join(" | "));
    }
    for w in &res.warnings {
        println!("warning: {w}");
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" {
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let run = |input: &str| -> Result<Result_, String> {
        json::parse(input).and_then(|v| analyze(&v))
    };
    match cmd {
        "--version" | "version" => println!("ara1779 1.0.0"),
        "demo" => {
            println!("ARA 1779 — Referee Decision Notebook (demo, fixed offline data)");
            match run(DEMO_JSON) {
                Ok(res) => print_result(&res),
                Err(e) => { eprintln!("{e}"); exit(1); }
            }
        }
        "analyze" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1779 analyze <file.json>");
                exit(2);
            };
            match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|s| run(&s)) {
                Ok(res) => print_result(&res),
                Err(e) => { eprintln!("{e}"); exit(1); }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(out, grafico_svg()) {
                Ok(()) => println!("wrote {out}"),
                Err(e) => { eprintln!("{e}"); exit(1); }
            }
        }
        "serve" => {
            if let Err(e) = serve() {
                eprintln!("{e}");
                exit(1);
            }
        }
        _ => {
            eprintln!("usage: ara1779 demo|analyze <file.json>|grafico [path]|serve|--version [--lang en|pt|es]");
            exit(2);
        }
    }
}
