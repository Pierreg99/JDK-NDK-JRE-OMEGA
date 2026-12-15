//! Original x86-64 leaf-function machine-code emitter. No executable mapping.
use crate::{Result, jre::{verify, Op}};
pub fn emit_x86_64(code: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for op in verify(code)? {
        match op {
            Op::Push(n) => { out.push(0x68); out.extend(n.to_le_bytes()); }
            Op::Add | Op::Sub | Op::Mul => {
                out.extend([0x59, 0x58]); // pop rcx; pop rax
                match op {
                    Op::Add => out.extend([0x01, 0xc8]),
                    Op::Sub => out.extend([0x29, 0xc8]),
                    Op::Mul => out.extend([0x0f, 0xaf, 0xc1]),
                    _ => return Err("invalid native operation".into()),
                }
                out.push(0x50); // push rax
            }
            Op::Neg => out.extend([0x58, 0xf7, 0xd8, 0x50]),
            Op::Return => out.extend([0x58, 0xc3]), // pop rax; ret
        }
    }
    Ok(out)
}
