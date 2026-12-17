use ara1359::*;
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1359 {}", VERSAO),
        "demo" => print!("{}", demo_text()),
        "grafico" => {
            let svg = grafico_svg();
            if let Some(path) = args.get(1) {
                std::fs::write(path, svg).expect("write grafico");
            } else {
                print!("{}", svg);
            }
        }
        "plan" => {
            let path = args.get(1).expect("usage: ara1359 plan <file.json>");
            let data = std::fs::read_to_string(path).expect("read file");
            match parse_projects(&data) {
                Ok(projects) => {
                    let p = plan(&projects);
                    for i in &p.items {
                        println!("- {} [{}] score {:.1} {} ({:.0}h)", i.project.name, i.project.technique, i.score, i.verdict, i.project.hours);
                        for s in &i.steps {
                            println!("    · {}", s);
                        }
                    }
                    println!("Materials: {}", p.materials.iter().map(|(m, c)| format!("{} x{}", m, c)).collect::<Vec<_>>().join(", "));
                    println!("Total bench time: {:.0}h · average score {:.1}", p.total_hours, p.average_score);
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "serve" => serve(),
        other => {
            eprintln!("unknown command: {}\nusage: ara1359 [demo|plan <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]", other);
            std::process::exit(2);
        }
    }
}

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1359 Craft Atelier at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("GET");
        let path = parts.next().unwrap_or("/");
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina_html()),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json", &format!("{{\"ok\":true,\"agente\":\"ara1359\",\"porta\":{}}}", PORTA)),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &plan_json(&plan(&demo_projects()))),
            ("POST", "/api/plan") => match parse_projects(body) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &plan_json(&plan(&p))),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json", &format!("{{\"error\":\"{}\"}}", esc(&e))),
            },
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}
