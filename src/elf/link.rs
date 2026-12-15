//! Canonical two-object linker for x86-64 Linux, not a general ELF loader.
use super::*;
const ENTRY:&[u8]=&[0xe8,0,0,0,0,0x89,0xc7,0xb8,60,0,0,0,0x0f,0x05];
pub fn entry_object()->Vec<u8>{
    let mut b=vec![0;64];let text=append(&mut b,ENTRY,16);
    let mut sym=[0;72];p32(&mut sym,24,1);sym[28]=0x12;p16(&mut sym,30,1);p64(&mut sym,40,ENTRY.len() as u64);
    p32(&mut sym,48,8);sym[52]=0x12;
    let sy=append(&mut b,&sym,8);
    let strings=b"\0_start\0omega_value\0";let st=append(&mut b,strings,1);
    let mut rela=[0;24];p64(&mut rela,0,1);p64(&mut rela,8,(2u64<<32)|2);p64(&mut rela,16,(-4i64) as u64);
    let re=append(&mut b,&rela,8);
    let names=b"\0.text\0.symtab\0.strtab\0.shstrtab\0.note.GNU-stack\0.rela.text\0";
    let sh=append(&mut b,names,1);let note=b.len() as u64;let so=append(&mut b,&[0;64],8);
    for s in [section(1,1,6,text,ENTRY.len() as u64,0,0,16,0),section(7,2,0,sy,72,3,1,8,24),
        section(15,3,0,st,strings.len() as u64,0,0,1,0),section(23,3,0,sh,names.len() as u64,0,0,1,0),
        section(33,1,0,note,0,0,0,1,0),section(49,4,0x40,re,24,2,1,8,24)]{b.extend(s);}
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");p16(&mut b,16,1);p16(&mut b,18,62);p32(&mut b,20,1);
    p64(&mut b,40,so);p16(&mut b,52,64);p16(&mut b,58,64);p16(&mut b,60,7);p16(&mut b,62,4);b
}
fn q(b:&[u8],o:usize)->Result<u64>{Ok(u64::from_le_bytes(b.get(o..o.checked_add(8).ok_or("offset")?).ok_or("truncated ELF")?.try_into().unwrap()))}
fn section_bytes(b:&[u8],i:usize)->Result<&[u8]>{
    let h=usize::try_from(q(b,40)?).map_err(|_|"section offset")?.checked_add(i.checked_mul(64).ok_or("section index")?).ok_or("section offset")?;
    let o=usize::try_from(q(b,h.checked_add(24).ok_or("offset")?)?).map_err(|_|"section offset")?;
    let n=usize::try_from(q(b,h.checked_add(32).ok_or("offset")?)?).map_err(|_|"section size")?;
    b.get(o..o.checked_add(n).ok_or("section size")?).ok_or_else(||"section out of bounds".into())
}
pub fn link(entry:&[u8],value:&[u8])->Result<Vec<u8>>{
    if entry!=entry_object() || value.len()>262144{return Err("unsupported object layout".into());}
    let code=section_bytes(value,1)?;
    if code.is_empty()||code.len()>131072||value!=value_object(code){return Err("noncanonical value object".into());}
    let rel=section_bytes(entry,6)?;
    let offset=q(rel,0)? as usize;let info=q(rel,8)?;let addend=q(rel,16)? as i64;
    if info!=(2u64<<32)|2 || offset!=1 || addend != -4{return Err("unsupported relocation".into());}
    let mut text=section_bytes(entry,1)?.to_vec();while text.len()%16!=0{text.push(0x90);}
    let symbol=text.len() as i64;
    let displacement=i32::try_from(symbol+addend-offset as i64).map_err(|_|"relocation overflow")?;
    text[offset..offset+4].copy_from_slice(&displacement.to_le_bytes());text.extend(code);
    let mut b=vec![0;4096];let base=0x400000u64;let entry_addr=base+4096;
    b.extend(text);let size=b.len() as u64;
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");p16(&mut b,16,2);p16(&mut b,18,62);p32(&mut b,20,1);
    p64(&mut b,24,entry_addr);p64(&mut b,32,64);p16(&mut b,52,64);p16(&mut b,54,56);p16(&mut b,56,2);
    p32(&mut b,64,1);p32(&mut b,68,5);p64(&mut b,80,base);p64(&mut b,88,base);p64(&mut b,96,size);p64(&mut b,104,size);p64(&mut b,112,4096);
    p32(&mut b,120,0x6474e551);p32(&mut b,124,6);p64(&mut b,168,16);
    Ok(b)
}
