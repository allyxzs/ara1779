//! Core: positioning score, cards, match-control index.
use crate::json::{escape, Json};

#[derive(Debug, Clone)]
pub struct Card {
    pub k: String,
    pub v: String,
}
#[derive(Debug, Clone)]
pub struct Row {
    pub label: String,
    pub cells: Vec<String>,
}
#[derive(Debug, Clone)]
pub struct Result_ {
    pub cards: Vec<Card>,
    pub rows: Vec<Row>,
    pub warnings: Vec<String>,
}

impl Result_ {
    pub fn to_json(&self) -> String {
        let cards: Vec<String> = self
            .cards
            .iter()
            .map(|c| format!("{{\"k\":\"{}\",\"v\":\"{}\"}}", escape(&c.k), escape(&c.v)))
            .collect();
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|r| {
                let cells: Vec<String> =
                    r.cells.iter().map(|c| format!("\"{}\"", escape(c))).collect();
                format!("{{\"label\":\"{}\",\"cells\":[{}]}}", escape(&r.label), cells.join(","))
            })
            .collect();
        let warns: Vec<String> =
            self.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
        format!(
            "{{\"cards\":[{}],\"rows\":[{}],\"warnings\":[{}]}}",
            cards.join(","),
            rows.join(","),
            warns.join(",")
        )
    }
}

/// Position score 0-100: distance ideal band 12-18 m, viewing angle ideal 30-60 deg.
pub fn position_score(distance_m: f64, angle_deg: f64) -> f64 {
    let dist = if (12.0..=18.0).contains(&distance_m) {
        100.0
    } else {
        (100.0 - (distance_m - 15.0).abs() * 4.0).max(0.0)
    };
    let ang = if (30.0..=60.0).contains(&angle_deg) {
        100.0
    } else {
        (100.0 - (angle_deg - 45.0).abs() * 2.0).max(0.0)
    };
    0.6 * dist + 0.4 * ang
}

pub const DEMO_JSON: &str = r#"{"incidents":[
 {"minute":12,"type":"foul","decision":"free kick","distance_m":14,"angle_deg":40},
 {"minute":34,"type":"foul","decision":"yellow","distance_m":16,"angle_deg":35},
 {"minute":58,"type":"handball","decision":"penalty","distance_m":21,"angle_deg":25},
 {"minute":77,"type":"dissent","decision":"yellow","distance_m":9,"angle_deg":50},
 {"minute":88,"type":"foul","decision":"red","distance_m":13,"angle_deg":45}]}"#;

pub fn analyze(input: &Json) -> Result<Result_, String> {
    let incidents = input
        .get("incidents")
        .and_then(|v| v.as_arr())
        .filter(|v| !v.is_empty())
        .ok_or("incidents must not be empty")?;
    let mut rows = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut score_sum = 0.0;
    let mut cards = 0usize;
    let mut card_minutes: Vec<f64> = Vec::new();
    for (i, inc) in incidents.iter().enumerate() {
        let minute = inc.get("minute").and_then(|v| v.as_f64())
            .ok_or(format!("incident {i}: minute required"))?;
        let distance = inc.get("distance_m").and_then(|v| v.as_f64())
            .ok_or(format!("incident {i}: distance_m required"))?;
        let angle = inc.get("angle_deg").and_then(|v| v.as_f64()).unwrap_or(45.0);
        if !(0.0..=130.0).contains(&minute) || distance <= 0.0 {
            return Err(format!("incident {i}: minute 0-130 and distance_m positive"));
        }
        let kind = inc.get("type").and_then(|v| v.as_str()).unwrap_or("incident");
        let decision = inc.get("decision").and_then(|v| v.as_str()).unwrap_or("-");
        if decision == "yellow" || decision == "red" {
            cards += 1;
            card_minutes.push(minute);
        }
        if distance > 25.0 && !warnings.iter().any(|w| w == "far") {
            warnings.push("far".to_string());
        }
        let score = position_score(distance, angle);
        score_sum += score;
        rows.push(Row {
            label: format!("{}' {}", minute as i64, kind),
            cells: vec![
                decision.to_string(),
                format!("{distance:.0} m"),
                format!("{score:.0} / 100"),
            ],
        });
    }
    // Card cluster: 3+ cards inside any 15-minute window.
    let mut cluster = false;
    for w in card_minutes.windows(3) {
        if w[2] - w[0] <= 15.0 {
            cluster = true;
        }
    }
    if cluster {
        warnings.push("card_cluster".to_string());
    }
    let avg = score_sum / incidents.len() as f64;
    let control = (avg - if cluster { 15.0 } else { 0.0 }).clamp(0.0, 100.0);
    Ok(Result_ {
        cards: vec![
            Card { k: "incidents".into(), v: format!("{}", incidents.len()) },
            Card { k: "avg_position".into(), v: format!("{avg:.0} / 100") },
            Card { k: "cards_shown".into(), v: format!("{cards}") },
            Card { k: "control_index".into(), v: format!("{control:.0} / 100") },
        ],
        rows,
        warnings,
    })
}

pub fn demo_series() -> (Vec<String>, Vec<f64>) {
    let labels = vec!["12'".into(), "34'".into(), "58'".into(), "77'".into(), "88'".into()];
    let values = vec![
        position_score(14.0, 40.0),
        position_score(16.0, 35.0),
        position_score(21.0, 25.0),
        position_score(9.0, 50.0),
        position_score(13.0, 45.0),
    ]
    .into_iter()
    .map(|v| (v * 10.0).round() / 10.0)
    .collect();
    (labels, values)
}
