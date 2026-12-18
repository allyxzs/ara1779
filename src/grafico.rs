use crate::nucleo::demo_series;

/// Deterministic demo chart SVG (byte-for-byte stable).
pub fn grafico_svg() -> String {
    let (labels, values) = demo_series();
    let mx = values.iter().cloned().fold(0.0f64, f64::max);
    let step = 560 / values.len();
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 700 300\"><rect width=\"700\" height=\"300\" fill=\"#171204\"/>\
         <text x=\"34\" y=\"38\" font-family=\"sans-serif\" font-size=\"19\" font-weight=\"bold\" fill=\"#f4f6f8\">Position score per incident</text>"
    );
    for (i, v) in values.iter().enumerate() {
        let h = 190.0 * v / mx;
        let x = 70 + i * step;
        let w = (step - 18).min(84);
        let fill = if i % 2 == 0 { "#facc15" } else { "#fb7185" };
        out.push_str(&format!(
            "<rect x=\"{x}\" y=\"{:.1}\" width=\"{w}\" height=\"{h:.1}\" rx=\"8\" fill=\"{fill}\"/>",
            250.0 - h
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{:.0}\" text-anchor=\"middle\" font-size=\"15\" fill=\"#eef4f7\">{v}</text>",
            x + w / 2,
            242.0 - h
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"274\" text-anchor=\"middle\" font-size=\"13\" fill=\"#b9c6cf\">{}</text>",
            x + w / 2,
            labels[i]
        ));
    }
    out.push_str("</svg>\n");
    out
}
