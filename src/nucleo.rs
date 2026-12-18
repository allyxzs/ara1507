
// ARA 1507 Overtime Calculator — overtime, night-shift and Sunday pay.
// Local, deterministic, no external crates.
// Educational planning tool: not legal advice, does not replace a lawyer
// or an accountant. Categories are summed as entered; do not enter the
// same hour in two categories unless your agreement really pays both.
use crate::json::{esc, fmt_num, Json};

#[derive(Clone, Debug)]
pub struct Row { pub category: String, pub hours: f64, pub multiplier: f64, pub value: f64 }
#[derive(Clone, Debug)]
pub struct Analysis {
    pub hourly_rate: f64, pub overtime50_value: f64, pub overtime100_value: f64,
    pub night_premium: f64, pub sunday_premium: f64, pub total_extra: f64,
    pub gross_estimate: f64, pub extra_share: f64,
    pub flags: Vec<String>, pub rows: Vec<Row>,
}

fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn analyze(input: &Json) -> Result<Analysis, String> {
    let salary = input.num("monthlySalary", 0.0);
    let monthly_hours = input.num("monthlyHours", 220.0);
    let ot50 = input.num("overtime50Hours", 0.0);
    let ot100 = input.num("overtime100Hours", 0.0);
    let night = input.num("nightHours", 0.0);
    let sunday = input.num("sundayHours", 0.0);
    if salary <= 0.0 { return Err("monthlySalary must be > 0".into()); }
    if monthly_hours <= 0.0 { return Err("monthlyHours must be > 0".into()); }
    if [ot50, ot100, night, sunday].iter().any(|v| *v < 0.0) {
        return Err("hours must be >= 0".into());
    }
    let hourly = salary / monthly_hours;
    // Overtime values are the full hour value; night/Sunday are the extra
    // premium on top of the normal hour (20% night, +100% Sunday).
    let v50 = hourly * 1.5 * ot50;
    let v100 = hourly * 2.0 * ot100;
    let vnight = hourly * 0.2 * night;
    let vsun = hourly * 1.0 * sunday;
    let total = v50 + v100 + vnight + vsun;
    let gross = salary + total;
    let mut flags = Vec::new();
    if ot50 + ot100 > 40.0 { flags.push("heavy_overtime".to_string()); }
    if night > 0.0 { flags.push("night_work".to_string()); }
    if sunday > 0.0 { flags.push("sunday_work".to_string()); }
    if total == 0.0 { flags.push("no_extras".to_string()); }
    let rows = vec![
        Row { category: "overtime50".into(), hours: ot50, multiplier: 1.5, value: r2(v50) },
        Row { category: "overtime100".into(), hours: ot100, multiplier: 2.0, value: r2(v100) },
        Row { category: "night".into(), hours: night, multiplier: 0.2, value: r2(vnight) },
        Row { category: "sunday".into(), hours: sunday, multiplier: 1.0, value: r2(vsun) },
    ];
    Ok(Analysis {
        hourly_rate: r2(hourly), overtime50_value: r2(v50), overtime100_value: r2(v100),
        night_premium: r2(vnight), sunday_premium: r2(vsun), total_extra: r2(total),
        gross_estimate: r2(gross),
        extra_share: if gross > 0.0 { r2(total / gross * 100.0) } else { 0.0 },
        flags, rows,
    })
}

pub fn demo_input() -> Json {
    crate::json::parse(r#"{"monthlySalary":4400,"monthlyHours":220,"overtime50Hours":16,"overtime100Hours":6,"nightHours":20,"sundayHours":8,"referenceDate":"2026-12-18"}"#).unwrap()
}

pub fn demo() -> Analysis { analyze(&demo_input()).unwrap() }

pub fn grafico_series() -> Vec<(String, f64)> {
    demo().rows.iter().map(|r| (r.category.clone(), r.value)).collect()
}

pub fn to_json(r: &Analysis) -> String {
    let flags: Vec<String> = r.flags.iter().map(|f| format!("\"{}\"", esc(f))).collect();
    let rows: Vec<String> = r.rows.iter().map(|x| format!(
        "{{\"category\":\"{}\",\"hours\":{},\"multiplier\":{},\"value\":{}}}",
        esc(&x.category), fmt_num(x.hours), fmt_num(x.multiplier), fmt_num(x.value))).collect();
    format!("{{\"hourlyRate\":{},\"overtime50Value\":{},\"overtime100Value\":{},\"nightPremium\":{},\"sundayPremium\":{},\"totalExtra\":{},\"grossEstimate\":{},\"extraShare\":{},\"flags\":[{}],\"rows\":[{}]}}",
        fmt_num(r.hourly_rate), fmt_num(r.overtime50_value), fmt_num(r.overtime100_value),
        fmt_num(r.night_premium), fmt_num(r.sunday_premium), fmt_num(r.total_extra),
        fmt_num(r.gross_estimate), fmt_num(r.extra_share),
        flags.join(","), rows.join(","))
}
