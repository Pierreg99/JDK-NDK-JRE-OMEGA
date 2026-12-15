//! Bounded stack-machine decoder, verifier and interpreter.
use crate::{Result, MAGIC, MAX_CODE};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op { Push(i32), Add, Sub, Mul, Neg, Return }
pub fn verify(code: &[u8]) -> Result<Vec<Op>> {
    if code.len() > MAX_CODE || !code.starts_with(MAGIC) { return Err("invalid size or magic/version".into()); }
    let mut ops = Vec::new(); let mut i = MAGIC.len(); let mut depth = 0usize;
    while i < code.len() {
        let tag = code[i]; i += 1;
        let op = match tag {
            1 => {
                let b = code.get(i..i+4).ok_or("truncated constant")?;
                i += 4; depth += 1;
                if depth > 256 { return Err("stack limit".into()); }
                Op::Push(i32::from_le_bytes(b.try_into().map_err(|_| "constant width")?))
            }
            2..=4 => {
                if depth < 2 { return Err("stack underflow".into()); }
                depth -= 1;
                match tag { 2 => Op::Add, 3 => Op::Sub, _ => Op::Mul }
            }
            5 => { if depth < 1 { return Err("stack underflow".into()); } Op::Neg }
            255 => {
                if depth != 1 || i != code.len() { return Err("invalid return or trailing bytes".into()); }
                ops.push(Op::Return); return Ok(ops);
            }
            _ => return Err(format!("unknown opcode {tag}")),
        };
        ops.push(op);
    }
    Err("missing return".into())
}
pub fn run(code: &[u8]) -> Result<i32> {
    let mut stack: Vec<i32> = Vec::new();
    for op in verify(code)? {
        match op {
            Op::Push(n) => stack.push(n),
            Op::Neg => { let n = stack.pop().ok_or("underflow")?; stack.push(n.wrapping_neg()); }
            Op::Return => return stack.pop().ok_or_else(|| "empty stack".into()),
            _ => {
                let b = stack.pop().ok_or("underflow")?; let a = stack.pop().ok_or("underflow")?;
                stack.push(match op { Op::Add => a.wrapping_add(b), Op::Sub => a.wrapping_sub(b), Op::Mul => a.wrapping_mul(b), _ => return Err("invalid operation".into()) });
            }
        }
    }
    Err("missing return".into())
}
