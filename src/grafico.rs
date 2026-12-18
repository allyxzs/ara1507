
// Deterministic SVG chart builder (std only).
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn build_grafico(series: &[(String, f64)], title: &str, accent: &str) -> String {
    let (w, h, base, top) = (900.0, 420.0, 340.0, 90.0);
    let peak = series.iter().map(|(_, v)| v.abs()).fold(1.0_f64, f64::max);
    let slot = (w - 120.0) / series.len().max(1) as f64;
    let bw = (slot * 0.58).min(90.0);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
         <rect width=\"{w}\" height=\"{h}\" rx=\"18\" fill=\"#0a0f1c\"/>\
         <text x=\"48\" y=\"52\" fill=\"#eef2ff\" font-size=\"26\" font-weight=\"800\" font-family=\"sans-serif\">{}</text>\
         <line x1=\"60\" y1=\"{base}\" x2=\"{}\" y2=\"{base}\" stroke=\"#334155\" stroke-width=\"2\"/>",
        esc(title), w - 40.0);
    for (i, (label, v)) in series.iter().enumerate() {
        let bh = (v.abs() / peak * (base - top)).max(4.0);
        let x = 70.0 + i as f64 * slot + (slot - bw) / 2.0;
        let y = base - bh;
        out.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{bw:.1}\" height=\"{bh:.1}\" rx=\"8\" fill=\"{accent}\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#eef2ff\" font-size=\"16\" font-weight=\"700\" text-anchor=\"middle\">{v:.2}</text>\
             <text x=\"{:.1}\" y=\"{}\" fill=\"#a5b4cf\" font-size=\"14\" text-anchor=\"middle\">{}</text>",
            x + bw / 2.0, y - 10.0, x + bw / 2.0, base + 28.0, esc(label)));
    }
    out.push_str("</svg>\n");
    out
}
