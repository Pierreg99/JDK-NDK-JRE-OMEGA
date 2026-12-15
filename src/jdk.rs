//! Restricted Java-like class frontend; only a static int value() method.
use crate::{Result, MAGIC, MAX_CODE};

pub(crate) fn tokenize(src: &str) -> Result<Vec<&str>> {
    if src.len() > 16384 || !src.is_ascii() { return Err("source limit or non-ASCII input".into()); }
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() { i += 1; continue; }
        let start = i;
        i += 1;
        if bytes[start].is_ascii_alphabetic() || bytes[start] == b'_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
        } else if bytes[start].is_ascii_digit() {
            while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
        } else if !b"{}();+-*=".contains(&bytes[start]) {
            return Err(format!("unsupported character at {start}"));
        }
        out.push(&src[start..i]);
        if out.len() > 2048 { return Err("token limit".into()); }
    }
    Ok(out)
}

pub(crate) struct Parser<'a> { pub(crate) t: Vec<&'a str>, pub(crate) pos: usize, pub(crate) code: Vec<u8> }
impl<'a> Parser<'a> {
    pub(crate) fn peek(&self) -> Option<&'a str> { self.t.get(self.pos).copied() }
    fn next(&mut self) -> Result<&'a str> {
        let v = self.peek().ok_or("unexpected end")?;
        self.pos += 1; Ok(v)
    }
    pub(crate) fn expect(&mut self, wanted: &str) -> Result<()> {
        let actual = self.next()?;
        if actual == wanted { Ok(()) } else { Err(format!("expected {wanted}, got {actual}")) }
    }
    pub(crate) fn expr(&mut self, depth: usize) -> Result<()> {
        if depth > 64 { return Err("nesting limit".into()); }
        self.term(depth)?;
        while let Some(op @ ("+" | "-")) = self.peek() {
            self.pos += 1; self.term(depth)?;
            self.code.push(if op == "+" { 2 } else { 3 });
        }
        Ok(())
    }
    fn term(&mut self, depth: usize) -> Result<()> {
        self.atom(depth)?;
        while self.peek() == Some("*") {
            self.pos += 1; self.atom(depth)?; self.code.push(4);
        }
        Ok(())
    }
    fn atom(&mut self, depth: usize) -> Result<()> {
        if depth > 64 { return Err("nesting limit".into()); }
        let token = self.next()?;
        if token == "(" {
            self.expr(depth + 1)?; self.expect(")")?;
        } else if token == "-" {
            self.atom(depth + 1)?; self.code.push(5);
        } else {
            if !token.bytes().all(|b| b.is_ascii_digit()) { return Err("expected decimal integer".into()); }
            let n: i32 = token.parse().map_err(|_| "integer out of range")?;
            self.code.push(1); self.code.extend(n.to_le_bytes());
        }
        Ok(())
    }
}
pub fn compile(src: &str) -> Result<Vec<u8>> {
    let mut p = Parser { t: tokenize(src)?, pos: 0, code: MAGIC.to_vec() };
    p.expect("public")?; p.expect("class")?;
    let name = p.next()?;
    if !name.as_bytes()[0].is_ascii_alphabetic() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || ["class","public","static","int","return","void","if","else","new","null","true","false"].contains(&name) {
        return Err("unsupported class name".into());
    }
    for t in ["{","public","static","int","value","(",")","{","return"] { p.expect(t)?; }
    p.expr(0)?;
    for t in [";","}","}"] { p.expect(t)?; }
    if p.peek().is_some() { return Err("trailing tokens".into()); }
    p.code.push(255);
    if p.code.len() > MAX_CODE { return Err("code limit".into()); }
    crate::jre::verify(&p.code)?;
    Ok(p.code)
}
