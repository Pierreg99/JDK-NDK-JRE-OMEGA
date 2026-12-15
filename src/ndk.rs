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

/// AAPCS64 leaf code: 16-byte aligned stack slots, W0 result, no callee-saved registers.
pub fn emit_aarch64(code:&[u8])->Result<Vec<u8>>{
    let mut out=Vec::new();
    fn word(out:&mut Vec<u8>,n:u32){out.extend(n.to_le_bytes());}
    for op in verify(code)?{
        match op{
            Op::Push(n)=>{let n=n as u32;word(&mut out,0x52800000|((n&0xffff)<<5));word(&mut out,0x72a00000|((n>>16)<<5));word(&mut out,0xb81f0fe0);}
            Op::Add|Op::Sub|Op::Mul=>{word(&mut out,0xb84107e1);word(&mut out,0xb84107e0);
                word(&mut out,match op{Op::Add=>0x0b010000,Op::Sub=>0x4b010000,_=>0x1b017c00});word(&mut out,0xb81f0fe0);}
            Op::Neg=>{word(&mut out,0xb84107e0);word(&mut out,0x4b0003e0);word(&mut out,0xb81f0fe0);}
            Op::Return=>{word(&mut out,0xb84107e0);word(&mut out,0xd65f03c0);}
        }
    }Ok(out)
}
