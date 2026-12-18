
use std::io::{Read, Write};
use std::net::TcpListener;
use ara1507::grafico::build_grafico;
use ara1507::json;
use ara1507::nucleo::{analyze, demo, grafico_series, to_json};
use ara1507::web::{health_json, PAGINA};

const PORTA: u16 = 15070;
const ENDPOINT: &str = "/api/calc";

pub fn handle(method: &str, url: &str, body: &str) -> (u16, String, &'static str) {
    match (method, url) {
        ("GET", "/") => (200, PAGINA.to_string(), "text/html"),
        ("GET", "/api/health") => (200, health_json(), "application/json"),
        ("GET", "/api/demo") => (200, to_json(&demo()), "application/json"),
        ("POST", u) if u == ENDPOINT => match json::parse(body).and_then(|v| analyze(&v)) {
            Ok(r) => (200, to_json(&r), "application/json"),
            Err(e) => (400, format!("{{\"error\":\"{}\"}}", json::esc(&e)), "application/json"),
        },
        _ => (404, "{\"error\":\"not found\"}".to_string(), "application/json"),
    }
}


fn pretty(json: &str) -> String {
    // Indent compact JSON for CLI display (deterministic).
    let mut out = String::new();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    for c in json.chars() {
        if in_str {
            out.push(c);
            if esc { esc = false; } else if c == '\\' { esc = true; }
            else if c == '"' { in_str = false; }
            continue;
        }
        match c {
            '"' => { in_str = true; out.push(c); }
            '{' | '[' => { depth += 1; out.push(c); out.push('\n'); out.push_str(&"  ".repeat(depth)); }
            '}' | ']' => { depth -= 1; out.push('\n'); out.push_str(&"  ".repeat(depth)); out.push(c); }
            ',' => { out.push(c); out.push('\n'); out.push_str(&"  ".repeat(depth)); }
            ':' => out.push_str(": "),
            _ => out.push(c),
        }
    }
    out
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1507 Overtime Calculator at http://127.0.0.1:{PORTA} (local only)");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let mut header_end = None;
            let mut content_len = 0usize;
            loop {
                match s.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(k) => {
                        buf.extend_from_slice(&chunk[..k]);
                        if header_end.is_none() {
                            if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                header_end = Some(p + 4);
                                let head = String::from_utf8_lossy(&buf[..p]).to_lowercase();
                                for line in head.lines() {
                                    if let Some(v) = line.strip_prefix("content-length:") {
                                        content_len = v.trim().parse().unwrap_or(0);
                                    }
                                }
                            }
                        }
                        if let Some(he) = header_end {
                            if buf.len() >= he + content_len { break; }
                        }
                    }
                    Err(_) => break,
                }
            }
            let text = String::from_utf8_lossy(&buf).to_string();
            let mut parts = text.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("");
            let mut it = head.split_whitespace();
            let method = it.next().unwrap_or("GET");
            let url = it.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let (status, payload, ctype) = handle(method, url, body);
            let resp = format!("HTTP/1.1 {status} OK\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
            let _ = s.write_all(resp.as_bytes());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = |cmd: &str| -> Result<(), String> {
        match cmd {
            "--version" | "version" => println!("ara1507 1.0.0"),
            "--help" | "help" => println!("Usage: ara1507 [demo | calc <file.json> | grafico [path] | serve | --version]"),
            "demo" => println!("{}", pretty(&to_json(&demo()))),
            "calc" => {
                let path = args.get(1).ok_or("usage: ara1507 calc <file.json>")?;
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                let v = json::parse(&text)?;
                println!("{}", pretty(&to_json(&analyze(&v)?)));
            }
            "grafico" => {
                let svg = build_grafico(&grafico_series(), "Overtime Calculator", "#f97316");
                match args.get(1) {
                    Some(p) => std::fs::write(p, svg).map_err(|e| e.to_string())?,
                    None => print!("{svg}"),
                }
            }
            "serve" => serve(),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    };
    if let Err(e) = run(cmd) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
