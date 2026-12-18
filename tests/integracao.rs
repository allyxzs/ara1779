use ara1779::grafico::grafico_svg;
use ara1779::json;
use ara1779::nucleo::{analyze, position_score, DEMO_JSON};
use ara1779::web::{handle, PAGINA_HTML};

#[test]
fn position_score_bands() {
    assert_eq!(position_score(15.0, 45.0), 100.0);
    assert!(position_score(35.0, 45.0) < 60.0);
    assert!(position_score(15.0, 5.0) < 100.0);
}

#[test]
fn demo_analyze() {
    let input = json::parse(DEMO_JSON).unwrap();
    let res = analyze(&input).unwrap();
    assert_eq!(res.rows.len(), 5);
    assert_eq!(res.cards[0].v, "5");
    assert_eq!(res.cards[2].v, "3");
    assert!(res.warnings.is_empty());
}

#[test]
fn warnings_far_and_cluster() {
    let input = json::parse(
        r#"{"incidents":[
          {"minute":10,"type":"foul","decision":"yellow","distance_m":30,"angle_deg":40},
          {"minute":14,"type":"foul","decision":"yellow","distance_m":14,"angle_deg":40},
          {"minute":20,"type":"foul","decision":"red","distance_m":14,"angle_deg":40}]}"#,
    )
    .unwrap();
    let res = analyze(&input).unwrap();
    assert!(res.warnings.iter().any(|w| w == "far"));
    assert!(res.warnings.iter().any(|w| w == "card_cluster"));
}

#[test]
fn validation() {
    assert!(analyze(&json::parse("{}").unwrap()).is_err());
    assert!(json::parse("not json").is_err());
}

#[test]
fn health_and_demo_endpoints() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1779\",\"porta\":17790}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"cards\""));
    let (code, _, _) = handle("POST", "/api/analyze", "{}");
    assert_eq!(code, 400);
}

#[test]
fn pagina_trilingue() {
    for want in ["\"en\":", "\"pt\":", "\"es\":", "localStorage",
                 "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGINA_HTML.contains(want), "missing {want}");
    }
    for key in ["title", "slogan", "analyze", "load_demo", "results", "limits", "col0", "col3"] {
        let needle = format!("\"{key}\":");
        assert!(PAGINA_HTML.matches(&needle).count() >= 3, "key {key}");
    }
}

#[test]
fn readmes_trilingues() {
    let links: [(&str, [&str; 3]); 3] = [
        ("README.md", ["README.pt-BR.md", "README.es.md", "assets/demo.gif"]),
        ("README.pt-BR.md", ["README.md", "README.es.md", "assets/demo.gif"]),
        ("README.es.md", ["README.md", "README.pt-BR.md", "assets/demo.gif"]),
    ];
    for (f, want) in links {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in want {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}
