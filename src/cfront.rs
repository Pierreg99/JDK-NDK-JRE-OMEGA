//! Independent restricted C grammar sharing the original arithmetic lowering.
use crate::{jdk::{tokenize,Parser}, jre::{self,Op}, Result,MAGIC};
pub fn compile(src:&str)->Result<Vec<u8>> {
    // Reject decrement and octal literals rather than silently reinterpret them.
    if src.contains("--") { return Err("decrement unsupported".into()); }
    let t=tokenize(src)?;
    if t.contains(&"=") { return locals::compile(t); }
    if t.iter().any(|s|s.len()>1 && s.as_bytes()[0]==b'0' && s.bytes().all(|b|b.is_ascii_digit())) { return Err("octal unsupported".into()); }
    let mut p=Parser{t,pos:0,code:MAGIC.to_vec()};
    for t in ["int","omega_value","(","void",")","{","return"] {p.expect(t)?;}
    p.expr(0)?;
    for t in [";","}"] {p.expect(t)?;}
    if p.peek().is_some(){return Err("trailing C tokens".into());}
    p.code.push(255);
    // Signed overflow is outside this C subset; reject at compile time.
    let mut stack:Vec<i32>=Vec::new();
    for op in jre::verify(&p.code)? {
        match op {
            Op::Push(n)=>stack.push(n),
            Op::Neg=>{let n=stack.pop().ok_or("stack")?; stack.push(n.checked_neg().ok_or("C signed overflow")?);}
            Op::Return=>{},
            _=>{let b=stack.pop().ok_or("stack")?;let a=stack.pop().ok_or("stack")?;
                stack.push(match op {Op::Add=>a.checked_add(b),Op::Sub=>a.checked_sub(b),Op::Mul=>a.checked_mul(b),_=>None}.ok_or("C signed overflow")?);}
        }
    }
    Ok(p.code)
}

mod locals;
