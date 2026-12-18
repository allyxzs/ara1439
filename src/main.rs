//! CLI + local server (127.0.0.1:14390), std only.
use std::io::{Read, Write};
use std::net::TcpListener;
use ara1439::{grafico, json, nucleo, web};

const PORT: u16 = 14390;
const VERSION: &str = "1.0.0";

fn head(lang: &str) -> &'static str {
    match lang {
        "pt" => "Ciclo de Vida Estelar — demo (2026-12-18)",
        "es" => "Ciclo de Vida Estelar — demo (2026-12-18)",
        _ => "Star Life Cycle — demo (2026-12-18)",
    }
}

fn respond(stream: &mut std::net::TcpStream, code: u32, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14390");
    println!("ARA 1439 Star Life Cycle at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let Ok(mut s) = stream else { continue };
        let mut buf = [0u8; 8192];
        let n = s.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let first = req.lines().next().unwrap_or("");
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        if first.starts_with("GET / ") {
            respond(&mut s, 200, "text/html; charset=utf-8", web::PAGE);
        } else if first.starts_with("GET /api/health") {
            respond(&mut s, 200, "application/json", &format!("{{\"ok\":true,\"agente\":\"ara1439\",\"porta\":{PORT}}}"));
        } else if first.starts_with("GET /api/demo") {
            respond(&mut s, 200, "application/json", &nucleo::demo_json());
        } else if first.starts_with("POST /api/star") {
            match json::get_f64(body, "mass").ok_or_else(|| "mass required".to_string()).and_then(nucleo::from_mass) {
                Ok(star) => respond(&mut s, 200, "application/json", &nucleo::star_json(&star)),
                Err(e) => respond(&mut s, 400, "application/json", &format!("{{\"error\":\"{e}\"}}")),
            }
        } else {
            respond(&mut s, 404, "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        if i + 1 < args.len() { lang = args[i + 1].clone(); args.drain(i..=i + 1); }
    }
    if !["en", "pt", "es"].contains(&lang.as_str()) {
        eprintln!("lang must be en|pt|es"); std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" => println!("ara1439 {VERSION}"),
        "demo" => {
            println!("{}", head(&lang));
            for p in nucleo::hr_points() {
                println!("  {:>6.2} M☉  class {}  {:>7.0} K  L {:>10.4}  life {:>9.4} Gyr  -> {}",
                    p.mass, p.spectral, p.temperature, p.luminosity, p.lifetime_gyr, p.fate);
            }
        }
        "star" => {
            let Some(path) = args.get(1) else { eprintln!("usage: star <file.json>"); std::process::exit(2) };
            let src = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
            match json::get_f64(&src, "mass").ok_or_else(|| "mass required".to_string()).and_then(nucleo::from_mass) {
                Ok(star) => println!("{}", nucleo::star_json(&star)),
                Err(e) => { eprintln!("{e}"); std::process::exit(2) }
            }
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            if let Some(path) = args.get(1) {
                std::fs::write(path, svg).expect("write grafico");
            } else { print!("{svg}"); }
        }
        "serve" => serve(),
        _ => { eprintln!("usage: demo | star <file.json> | grafico [path] | serve | --version"); std::process::exit(2) }
    }
}
