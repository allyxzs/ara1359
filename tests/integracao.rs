use ara1359::*;
use std::collections::BTreeSet;

fn keys_of(html: &str, lang: &str) -> BTreeSet<String> {
    let start = html.find(&format!("{}:{{", lang)).unwrap() + lang.len() + 2;
    let rest = &html[start..];
    let end = rest.find("\n}").unwrap();
    rest[..end]
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"'))
        .filter_map(|l| l.split('"').next())
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn score_rewards_low_waste_and_difficulty() {
    let easy = Project { name: "a".into(), technique: "sewing".into(), materials: vec!["linen".into()], hours: 4.0, difficulty: 1.0, waste: 2.0, inspiration: "x".into() };
    let hard = Project { difficulty: 5.0, waste: 60.0, hours: 40.0, ..easy.clone() };
    assert!(score(&easy) > 85.0);
    assert!(score(&hard) < score(&easy));
    assert_eq!(verdict(80.0), "bench-ready");
    assert_eq!(verdict(10.0), "rethink-materials");
}

#[test]
fn plan_aggregates_materials_and_sorts() {
    let p = plan(&demo_projects());
    assert_eq!(p.items.len(), 5);
    assert!(p.items.windows(2).all(|w| w[0].score >= w[1].score));
    assert_eq!(p.materials[0], ("cotton yarn".to_string(), 3));
    assert_eq!(p.total_hours, 56.0);
    assert!(p.average_score > 50.0);
    assert_eq!(p.items[0].steps.len(), 4);
}

#[test]
fn parses_example_json() {
    let data = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/projetos.json")).unwrap();
    let projects = parse_projects(&data).unwrap();
    assert_eq!(projects.len(), 5);
    assert_eq!(projects[0].materials.len(), 3);
    assert!(parse_projects("[]").is_err());
}

#[test]
fn demo_and_chart_are_deterministic() {
    assert_eq!(demo_text(), demo_text());
    assert!(demo_text().contains("Craft Atelier"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1359"));
    let json = plan_json(&plan(&demo_projects()));
    assert!(json.contains("\"average_score\""));
}

#[test]
fn page_is_trilingual_with_equal_keys() {
    let html = pagina_html();
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1359-lang"] {
        assert!(html.contains(marker), "missing {}", marker);
    }
    let (en, pt, es) = (keys_of(&html, "en"), keys_of(&html, "pt"), keys_of(&html, "es"));
    assert!(en.len() >= 12);
    assert_eq!(en, pt);
    assert_eq!(en, es);
}

#[test]
fn readmes_exist_and_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}
