//! ARA 1359 Craft Atelier — craft-inspired project planner (std only).
use std::collections::BTreeMap;

pub const PORTA: u16 = 13590;
pub const VERSAO: &str = "1.0.0";

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub name: String,
    pub technique: String,
    pub materials: Vec<String>,
    pub hours: f64,
    pub difficulty: f64, // 1..5
    pub waste: f64,      // percent 0..100
    pub inspiration: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub project: Project,
    pub score: f64,
    pub verdict: &'static str,
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub items: Vec<Planned>,
    pub materials: Vec<(String, usize)>,
    pub total_hours: f64,
    pub average_score: f64,
}

pub fn score(p: &Project) -> f64 {
    let mut s = 100.0 - p.difficulty.clamp(1.0, 5.0) * 6.0 - p.waste.clamp(0.0, 100.0) * 0.8;
    if p.hours > 20.0 {
        s -= (p.hours - 20.0) * 0.5;
    }
    s += (p.materials.len().min(5) as f64) * 2.0;
    (s.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

pub fn verdict(score: f64) -> &'static str {
    if score >= 75.0 {
        "bench-ready"
    } else if score >= 55.0 {
        "prototype-first"
    } else {
        "rethink-materials"
    }
}

pub fn steps(p: &Project) -> Vec<String> {
    vec![
        format!("Sketch the {} piece inspired by {}", p.technique, p.inspiration),
        format!("Prepare materials: {}", p.materials.join(", ")),
        format!("Build the main form ({:.0}h at the bench)", p.hours),
        "Finish, photograph and note what the material taught you".to_string(),
    ]
}

pub fn plan(projects: &[Project]) -> Plan {
    let mut items: Vec<Planned> = projects
        .iter()
        .map(|p| {
            let s = score(p);
            Planned { project: p.clone(), score: s, verdict: verdict(s), steps: steps(p) }
        })
        .collect();
    items.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for p in projects {
        for m in &p.materials {
            *counts.entry(m.clone()).or_insert(0) += 1;
        }
    }
    let mut materials: Vec<(String, usize)> = counts.into_iter().collect();
    materials.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total_hours = projects.iter().map(|p| p.hours).sum();
    let average_score = if items.is_empty() {
        0.0
    } else {
        (items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64 * 10.0).round() / 10.0
    };
    Plan { items, materials, total_hours, average_score }
}

pub fn demo_projects() -> Vec<Project> {
    let mk = |name: &str, technique: &str, materials: &[&str], hours: f64, difficulty: f64, waste: f64, inspiration: &str| Project {
        name: name.into(),
        technique: technique.into(),
        materials: materials.iter().map(|s| s.to_string()).collect(),
        hours,
        difficulty,
        waste,
        inspiration: inspiration.into(),
    };
    vec![
        mk("Indigo table runner", "weaving", &["cotton yarn", "indigo dye", "wooden beads"], 14.0, 3.0, 8.0, "river stripes"),
        mk("Clay herb pots", "ceramics", &["clay", "glaze", "cork"], 9.0, 2.0, 12.0, "kitchen garden"),
        mk("Patchwork tote", "sewing", &["linen scraps", "cotton yarn", "leather strap"], 6.0, 2.0, 4.0, "market awnings"),
        mk("Carved cedar box", "woodwork", &["cedar", "beeswax", "brass hinge"], 22.0, 4.0, 18.0, "old recipe cards"),
        mk("Braided wall hanging", "macrame", &["cotton yarn", "driftwood"], 5.0, 1.0, 3.0, "fishing nets"),
    ]
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn plan_json(plan: &Plan) -> String {
    let items: Vec<String> = plan
        .items
        .iter()
        .map(|i| {
            format!(
                "{{\"name\":\"{}\",\"technique\":\"{}\",\"score\":{:.1},\"verdict\":\"{}\",\"hours\":{:.1},\"steps\":[{}]}}",
                esc(&i.project.name),
                esc(&i.project.technique),
                i.score,
                i.verdict,
                i.project.hours,
                i.steps.iter().map(|s| format!("\"{}\"", esc(s))).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    let mats: Vec<String> = plan
        .materials
        .iter()
        .map(|(m, c)| format!("{{\"material\":\"{}\",\"uses\":{}}}", esc(m), c))
        .collect();
    format!(
        "{{\"items\":[{}],\"materials\":[{}],\"total_hours\":{:.1},\"average_score\":{:.1}}}",
        items.join(","),
        mats.join(","),
        plan.total_hours,
        plan.average_score
    )
}

pub fn demo_text() -> String {
    let p = plan(&demo_projects());
    let mut out = String::from("ARA 1359 Craft Atelier — demo (fixed fictional data, reference 2026-12-17)\n");
    for i in &p.items {
        out += &format!("- {} [{}] score {:.1} {} ({:.0}h)\n", i.project.name, i.project.technique, i.score, i.verdict, i.project.hours);
    }
    out += &format!("Materials: {}\n", p.materials.iter().map(|(m, c)| format!("{} x{}", m, c)).collect::<Vec<_>>().join(", "));
    out += &format!("Total bench time: {:.0}h · average score {:.1}\n", p.total_hours, p.average_score);
    out
}

pub fn grafico_svg() -> String {
    let p = plan(&demo_projects());
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 420\" font-family=\"sans-serif\">\n<rect width=\"800\" height=\"420\" fill=\"#0b1026\"/>\n<text x=\"40\" y=\"48\" font-size=\"26\" fill=\"#f8fafc\">ARA 1359 — project scores</text>\n");
    for (idx, i) in p.items.iter().enumerate() {
        let y = 84 + idx * 62;
        let w = (i.score * 5.2) as i64;
        let color = if idx % 2 == 0 { "#6366f1" } else { "#38bdf8" };
        s += &format!("<text x=\"40\" y=\"{}\" font-size=\"16\" fill=\"#cbd5e1\">{}</text>\n", y + 20, i.project.name);
        s += &format!("<rect x=\"40\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"{}\"/>\n", y + 28, w, color);
        s += &format!("<text x=\"{}\" y=\"{}\" font-size=\"16\" fill=\"#f8fafc\">{:.1}</text>\n", 52 + w, y + 45, i.score);
    }
    s += "</svg>\n";
    s
}

// ---- minimal JSON reader (array of flat objects; string/number/string-array) ----
pub fn parse_projects(input: &str) -> Result<Vec<Project>, String> {
    let objs = split_objects(input)?;
    let mut out = Vec::new();
    for o in objs {
        let name = get_string(&o, "name").ok_or("missing name")?;
        out.push(Project {
            name,
            technique: get_string(&o, "technique").unwrap_or_else(|| "craft".into()),
            materials: get_array(&o, "materials"),
            hours: get_number(&o, "hours").unwrap_or(0.0),
            difficulty: get_number(&o, "difficulty").unwrap_or(3.0),
            waste: get_number(&o, "waste").unwrap_or(0.0),
            inspiration: get_string(&o, "inspiration").unwrap_or_else(|| "the bench".into()),
        });
    }
    if out.is_empty() {
        return Err("no projects found".into());
    }
    Ok(out)
}

fn split_objects(input: &str) -> Result<Vec<String>, String> {
    let mut objs = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut prev = '\0';
    for (i, ch) in input.char_indices() {
        if in_str {
            if ch == '"' && prev != '\\' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
        } else if ch == '{' {
            if depth == 0 {
                start = Some(i);
            }
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth == 0 {
                if let Some(s) = start.take() {
                    objs.push(input[s..=i].to_string());
                }
            }
        }
        prev = ch;
    }
    if objs.is_empty() {
        return Err("expected a JSON array of projects".into());
    }
    Ok(objs)
}

fn after_key<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start();
    rest.strip_prefix(':').map(|r| r.trim_start())
}

fn get_string(obj: &str, key: &str) -> Option<String> {
    let rest = after_key(obj, key)?.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => {
                if let Some(n) = chars.next() {
                    out.push(match n { 'n' => '\n', 't' => '\t', other => other });
                }
            }
            _ => out.push(ch),
        }
    }
    None
}

fn get_number(obj: &str, key: &str) -> Option<f64> {
    let rest = after_key(obj, key)?;
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    num.parse().ok()
}

fn get_array(obj: &str, key: &str) -> Vec<String> {
    let Some(rest) = after_key(obj, key) else { return Vec::new() };
    let Some(rest) = rest.strip_prefix('[') else { return Vec::new() };
    let end = rest.find(']').unwrap_or(rest.len());
    let inner = &rest[..end];
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    let mut prev = '\0';
    for ch in inner.chars() {
        match &mut cur {
            None => {
                if ch == '"' {
                    cur = Some(String::new());
                }
            }
            Some(s) => {
                if ch == '"' && prev != '\\' {
                    out.push(std::mem::take(s));
                    cur = None;
                } else if ch != '\\' {
                    s.push(ch);
                }
            }
        }
        prev = ch;
    }
    out
}

pub fn pagina_html() -> String {
    include_str!("pagina.html").to_string()
}
