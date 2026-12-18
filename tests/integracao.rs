
use ara1507::json;
use ara1507::nucleo::{analyze, demo, grafico_series, to_json};
use ara1507::web::{health_json, PAGINA};

#[test]
fn demo_exact_and_deterministic() {
    let d = demo(); // hourly = 4400/220 = 20
    assert_eq!(d.hourly_rate, 20.0);
    assert_eq!(d.overtime50_value, 480.0);
    assert_eq!(d.overtime100_value, 240.0);
    assert_eq!(d.night_premium, 80.0);
    assert_eq!(d.sunday_premium, 160.0);
    assert_eq!(d.total_extra, 960.0);
    assert_eq!(d.gross_estimate, 5360.0);
    assert!(d.flags.contains(&"night_work".to_string()));
    assert_eq!(to_json(&demo()), to_json(&d));
}

#[test]
fn no_extras_and_heavy_overtime() {
    let r = analyze(&json::parse(r#"{"monthlySalary":3000}"#).unwrap()).unwrap();
    assert!(r.flags.contains(&"no_extras".to_string()));
    let r = analyze(&json::parse(r#"{"monthlySalary":3000,"overtime50Hours":50}"#).unwrap()).unwrap();
    assert!(r.flags.contains(&"heavy_overtime".to_string()));
}

#[test]
fn validation() {
    assert!(analyze(&json::parse(r#"{"monthlySalary":0}"#).unwrap()).is_err());
    assert!(analyze(&json::parse(r#"{"monthlySalary":100,"nightHours":-1}"#).unwrap()).is_err());
    assert!(json::parse("{oops").is_err());
}

#[test]
fn chart_series_from_demo() {
    assert_eq!(grafico_series().len(), 4);
    assert_eq!(grafico_series()[0].1, 480.0);
}

#[test]
fn i18n_three_languages_same_keys() {
    let start = PAGINA.find("/*I18N*/").unwrap() + 8;
    let end = PAGINA.find("/*\\/I18N*/").unwrap();
    let d = json::parse(&PAGINA[start..end]).unwrap();
    let keys = |lang: &str| -> Vec<String> {
        match d.get(lang) {
            Some(json::Json::Obj(m)) => m.keys().cloned().collect(),
            _ => panic!("missing {lang}"),
        }
    };
    assert_eq!(keys("pt"), keys("en"));
    assert_eq!(keys("es"), keys("en"));
    assert!(keys("en").len() >= 20);
    for l in ["en", "pt", "es"] {
        assert!(PAGINA.contains(&format!("data-lang=\"{l}\"")));
    }
    assert!(PAGINA.contains("localStorage"));
    assert!(PAGINA.contains("||\"en\""));
    assert!(PAGINA.contains("not legal advice"));
    assert!(PAGINA.contains("não substitui advogado"));
    assert!(PAGINA.contains("no sustituye a un abogado"));
}

#[test]
fn readmes_trilingual_and_disclaimer() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(en.contains("assets/demo.gif"));
    assert!(en.contains("not legal advice"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("não substitui advogado"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("no sustituye a un abogado"));
}

#[test]
fn health_json_shape() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1507\",\"porta\":15070}");
}

