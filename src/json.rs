
// Minimal JSON parser/serializer helpers (std only, no external crates).
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.get(key) } else { None }
    }
    pub fn num(&self, key: &str, default: f64) -> f64 {
        match self.get(key) { Some(Json::Num(v)) => *v, _ => default }
    }
    pub fn boolean(&self, key: &str, default: bool) -> bool {
        match self.get(key) { Some(Json::Bool(v)) => *v, _ => default }
    }
    pub fn text(&self, key: &str) -> String {
        match self.get(key) { Some(Json::Str(s)) => s.clone(), _ => String::new() }
    }
}

pub fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn fmt_num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() && r.abs() < 1e15 { format!("{}", r as i64) }
    else { format!("{:.2}", r) }
}

struct Parser<'a> { b: &'a [u8], i: usize }
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> {
        self.ws(); self.b.get(self.i).copied().ok_or_else(|| "unexpected end".to_string())
    }
    fn value(&mut self) -> Result<Json, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut m = BTreeMap::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Json::Obj(m)); }
                loop {
                    let k = match self.value()? { Json::Str(s) => s, _ => return Err("object key must be string".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); }
                    self.i += 1;
                    let v = self.value()?;
                    m.insert(k, v);
                    match self.peek()? {
                        b',' => { self.i += 1; }
                        b'}' => { self.i += 1; break; }
                        _ => return Err("expected , or }".into()),
                    }
                }
                Ok(Json::Obj(m)) }
            b'[' => { self.i += 1; let mut a = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Json::Arr(a)); }
                loop {
                    a.push(self.value()?);
                    match self.peek()? {
                        b',' => { self.i += 1; }
                        b']' => { self.i += 1; break; }
                        _ => return Err("expected , or ]".into()),
                    }
                }
                Ok(Json::Arr(a)) }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => { self.lit("true")?; Ok(Json::Bool(true)) }
            b'f' => { self.lit("false")?; Ok(Json::Bool(false)) }
            b'n' => { self.lit("null")?; Ok(Json::Null) }
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) }
        else { Err(format!("invalid literal, expected {s}")) }
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e {
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'), b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.b.get(self.i..self.i+4).ok_or("bad \\u")?)
                                .map_err(|_| "bad \\u")?;
                            let code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                            self.i += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                _ => {
                    // copy full UTF-8 char
                    let start = self.i - 1;
                    let mut end = self.i;
                    while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 { end += 1; }
                    out.push_str(std::str::from_utf8(&self.b[start..end]).map_err(|_| "bad utf8")?);
                    self.i = end;
                }
            }
        }
        Ok(out)
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        if start == self.i { return Err("invalid value".into()); }
        std::str::from_utf8(&self.b[start..self.i]).unwrap().parse::<f64>()
            .map(Json::Num).map_err(|_| "invalid number".to_string())
    }
}

pub fn parse(s: &str) -> Result<Json, String> {
    let mut p = Parser { b: s.as_bytes(), i: 0 };
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
