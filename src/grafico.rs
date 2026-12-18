//! HR diagram as deterministic SVG (log temperature reversed, log luminosity).
use crate::nucleo::hr_points;

pub fn grafico_svg() -> String {
    let (w, h) = (900.0, 520.0);
    let (x0, x1, y0, y1) = (90.0, 840.0, 70.0, 440.0);
    // temperature 2500..45000 K (hot on the left), luminosity 1e-4..1e6 Lsun
    let px = |t: f64| x0 + (45000f64.log10() - t.log10()) / (45000f64.log10() - 2500f64.log10()) * (x1 - x0);
    let py = |l: f64| y1 - (l.log10() + 4.0) / 10.0 * (y1 - y0);
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">"));
    s.push_str(&format!("<rect width=\"{w}\" height=\"{h}\" fill=\"#0b1020\"/>"));
    s.push_str("<text x=\"90\" y=\"44\" fill=\"#fde68a\" font-size=\"26\" font-family=\"monospace\">Star Life Cycle — HR diagram (main sequence)</text>");
    for (t, lab) in [(30000.0, "O"), (10000.0, "B"), (7500.0, "A"), (6000.0, "F"), (5200.0, "G"), (3700.0, "K"), (3000.0, "M")] {
        let x = px(t);
        s.push_str(&format!("<line x1=\"{x:.1}\" y1=\"{y0}\" x2=\"{x:.1}\" y2=\"{y1}\" stroke=\"#2a3050\"/>"));
        s.push_str(&format!("<text x=\"{x:.1}\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"17\" text-anchor=\"middle\" font-family=\"monospace\">{lab}</text>", y1 + 28.0));
    }
    let pts = hr_points();
    let line: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", px(p.temperature), py(p.luminosity))).collect();
    s.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"#fde68a\" stroke-width=\"4\"/>", line.join(" ")));
    for p in &pts {
        let sun = (p.mass - 1.0).abs() < 1e-9;
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{}\" fill=\"{}\" stroke=\"#0b1020\"/>",
            px(p.temperature), py(p.luminosity), if sun { 11 } else { 7 },
            if sun { "#ffffff" } else { "#fde68a" }
        ));
    }
    s.push_str("<text x=\"90\" y=\"505\" fill=\"#94a3b8\" font-size=\"15\" font-family=\"monospace\">temperature → (hot left) · luminosity ↑ · white dot = Sun</text>");
    s.push_str("</svg>\n");
    s
}
