//! ELF64 little-endian ET_REL for Linux/System V x86-64. See link module for limited relocations.
use crate::{ndk, Result};
fn p16(b:&mut [u8],o:usize,n:u16){b[o..o+2].copy_from_slice(&n.to_le_bytes());}
fn p32(b:&mut [u8],o:usize,n:u32){b[o..o+4].copy_from_slice(&n.to_le_bytes());}
fn p64(b:&mut [u8],o:usize,n:u64){b[o..o+8].copy_from_slice(&n.to_le_bytes());}
fn append(b:&mut Vec<u8>,v:&[u8],alignment:usize)->u64 {
    while b.len()%alignment!=0 {b.push(0);}
    let o=b.len() as u64; b.extend(v); o
}
fn section(name:u32,kind:u32,flags:u64,off:u64,size:u64,link:u32,info:u32,align:u64,entsize:u64)->[u8;64]{
    let mut s=[0;64]; p32(&mut s,0,name); p32(&mut s,4,kind); p64(&mut s,8,flags);
    p64(&mut s,24,off);p64(&mut s,32,size);p32(&mut s,40,link);p32(&mut s,44,info);p64(&mut s,48,align);p64(&mut s,56,entsize);s
}
pub fn emit(ombc:&[u8])->Result<Vec<u8>> {
    let code=ndk::emit_x86_64(ombc)?;
    Ok(value_object(&code))
}
pub(crate) fn value_object(code:&[u8])->Vec<u8>{
    object(code,62,"omega_value")
}
fn object(code:&[u8],machine:u16,symbol:&str)->Vec<u8>{
    let mut b=vec![0;64]; let text=append(&mut b,code,16);
    let mut symbols=[0;48]; p32(&mut symbols,24,1); symbols[28]=0x12; p16(&mut symbols,30,1);
    p64(&mut symbols,40,code.len() as u64);
    let sym=append(&mut b,&symbols,8);
    let mut strings=vec![0];strings.extend(symbol.as_bytes());strings.push(0); let strtab=append(&mut b,&strings,1);
    let names=b"\0.text\0.symtab\0.strtab\0.shstrtab\0.note.GNU-stack\0";
    let shstr=append(&mut b,names,1);
    let note=b.len() as u64;
    let shoff=append(&mut b,&[0;64],8);
    for s in [
        section(1,1,6,text,code.len() as u64,0,0,16,0),
        section(7,2,0,sym,48,3,1,8,24),
        section(15,3,0,strtab,strings.len() as u64,0,0,1,0),
        section(23,3,0,shstr,names.len() as u64,0,0,1,0),
        section(33,1,0,note,0,0,0,1,0),
    ] { b.extend(s); }
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    p16(&mut b,16,1);p16(&mut b,18,machine);p32(&mut b,20,1);
    p64(&mut b,40,shoff);p16(&mut b,52,64);p16(&mut b,58,64);p16(&mut b,60,6);p16(&mut b,62,4);
    b
}

mod link;
pub use link::{entry_object,link};

mod multi;
pub use multi::link_many;

pub fn emit_c_native(p:&crate::c_runtime::Program)->Result<Vec<u8>>{Ok(value_object(&p.emit_x86_64()?))}

/// Freestanding Android-compatible relocatable leaf object, no sysroot or Bionic dependency.
pub fn emit_android(ombc:&[u8],abi:&str,jni:bool)->Result<Vec<u8>>{
    let (machine,code)=match abi{"arm64-v8a"=>(183,ndk::emit_aarch64(ombc)?),"x86_64"=>(62,ndk::emit_x86_64(ombc)?),_=>return Err("native backend unavailable for ABI".into())};
    Ok(object(&code,machine,if jni{"Java_omega_Probe_value"}else{"omega_value"}))
}

pub fn emit_c_arm64(p:&crate::c_runtime::Program)->Result<Vec<u8>>{Ok(object(&p.emit_aarch64()?,183,"omega_value"))}
