use ara1439::{grafico, json, nucleo, web};
use std::collections::BTreeSet;

#[test]
fn sun_is_g_class() {
    let s = nucleo::from_mass(1.0).unwrap();
    assert_eq!(s.spectral, "G");
    assert!((s.temperature - 5778.0).abs() < 1.0);
    assert!((s.lifetime_gyr - 10.0).abs() < 1e-9);
    assert_eq!(s.fate, "carbon-oxygen-white-dwarf");
}
#[test]
fn massive_star_short_lived() {
    let s = nucleo::from_mass(15.0).unwrap();
    assert!(s.lifetime_gyr < 0.02);
    assert_eq!(s.fate, "neutron-star");
    assert!(s.temperature > 20000.0);
}
#[test]
fn fates_by_mass() {
    assert_eq!(nucleo::fate(0.05), "brown-dwarf");
    assert_eq!(nucleo::fate(30.0), "black-hole");
    assert_eq!(nucleo::fate(0.3), "helium-white-dwarf");
}
#[test]
fn mass_range_validated() {
    assert!(nucleo::from_mass(0.0).is_err());
    assert!(nucleo::from_mass(1000.0).is_err());
}
#[test]
fn stages_end_in_fate() {
    let st = nucleo::stages(1.0);
    assert_eq!(st.last().unwrap().0, "carbon-oxygen-white-dwarf");
    assert!(nucleo::stages(10.0).iter().any(|(n, _)| *n == "supernova"));
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("#fde68a"));
}
#[test]
fn json_extract() {
    assert_eq!(json::get_f64("{\"mass\": 2.5}", "mass"), Some(2.5));
    assert_eq!(json::get_f64("{}", "mass"), None);
}
fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let block = web::PAGE.split(&format!("{lang}:{{")).nth(1).unwrap().split("\n}").next().unwrap();
    block.split('"').skip(1).step_by(2).filter(|s| s.chars().all(|c| c.is_ascii_lowercase())).map(|s| s.to_string()).collect()
}
#[test]
fn trilingual_keys_match() {
    assert_eq!(i18n_keys("en"), i18n_keys("pt"));
    assert_eq!(i18n_keys("en"), i18n_keys("es"));
    assert!(i18n_keys("en").len() >= 12);
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "ara1439-lang", "localStorage"] {
        assert!(web::PAGE.contains(s), "{s}");
    }
}
#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        assert!(std::path::Path::new(root).join(f).exists(), "{f}");
    }
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}
