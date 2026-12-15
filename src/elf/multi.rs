//! Restricted ELF64 linker with text/rodata and selected x86-64 relocations.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
fn read(b:&[u8],p:usize,n:usize)->Result<&[u8]>{b.get(p..p.checked_add(n).ok_or("offset overflow")?).ok_or_else(||"truncated ELF".into())}
fn u16(b:&[u8],p:usize)->Result<u16>{Ok(u16::from_le_bytes(read(b,p,2)?.try_into().unwrap()))}
fn u32(b:&[u8],p:usize)->Result<u32>{Ok(u32::from_le_bytes(read(b,p,4)?.try_into().unwrap()))}
fn u64(b:&[u8],p:usize)->Result<u64>{Ok(u64::from_le_bytes(read(b,p,8)?.try_into().unwrap()))}
fn uz(n:u64)->Result<usize>{usize::try_from(n).map_err(|_|"ELF width".into())}
fn name(b:&[u8],p:usize)->Result<String>{let s=b.get(p..).ok_or("string offset")?;let n=s.iter().position(|&x|x==0).ok_or("unterminated name")?;if n>128||!s[..n].is_ascii(){return Err("symbol name limit".into());}Ok(String::from_utf8(s[..n].to_vec()).map_err(|_|"name encoding")?)}
struct Section<'a>{kind:u32,flags:u64,link:usize,info:usize,align:usize,entsize:usize,bytes:&'a[u8],name:String}
struct Symbol{name:String,defined:bool,offset:usize,ro:bool}
struct Object{code:Vec<u8>,align:usize,ro:Vec<u8>,ro_align:usize,symbols:Vec<Symbol>,relocs:Vec<(bool,usize,usize,i64,u32)>}
fn parse(b:&[u8])->Result<Object>{
    if b.len()>262144||read(b,0,7)?!=b"\x7fELF\x02\x01\x01"||u16(b,16)?!=1||u16(b,18)?!=62||u32(b,20)?!=1||u16(b,58)?!=64{return Err("unsupported ELF header".into());}
    let off=uz(u64(b,40)?)?;let count=u16(b,60)? as usize;let names=u16(b,62)? as usize;
    if !(1..=64).contains(&count)||names>=count{return Err("section limit".into());}
    let headers=read(b,off,count*64)?;
    let raw=|i:usize|->Result<&[u8]>{let h=read(headers,i*64,64)?;read(b,uz(u64(h,24)?)?,uz(u64(h,32)?)?)};
    let st=raw(names)?;let mut sections=Vec::new();
    for i in 0..count{let h=read(headers,i*64,64)?;let kind=u32(h,4)?;let flags=u64(h,8)?;let len=uz(u64(h,32)?)?;
        if kind==8&&len!=0{return Err("nonempty NOBITS unsupported".into());}
        let data=if kind==8{&[][..]}else{raw(i)?};let n=name(st,u32(h,0)? as usize)?;
        if flags&2!=0&&n!=".text"&&n!=".rodata"&&len!=0{return Err("unsupported allocatable section".into());}
        sections.push(Section{kind,flags,link:u32(h,40)? as usize,info:u32(h,44)? as usize,align:uz(u64(h,48)?)?,entsize:uz(u64(h,56)?)?,bytes:data,name:n});
    }
    let ti=sections.iter().position(|s|s.name==".text"&&s.kind==1&&s.flags==6).ok_or("missing text")?;
    let text=&sections[ti];let align=text.align.max(1);if !align.is_power_of_two()||align>4096||text.bytes.is_empty(){return Err("text alignment/size".into());}
    let ri=sections.iter().position(|s|s.name==".rodata"&&s.kind==1&&s.flags==2);
    if sections.iter().filter(|s|s.name==".rodata").count()>usize::from(ri.is_some()){return Err("unsupported rodata layout".into());}
    let (ro,ro_align)=ri.map(|i|(sections[i].bytes,sections[i].align.max(1))).unwrap_or((&[][..],1));
    if !ro_align.is_power_of_two()||ro_align>4096{return Err("rodata alignment".into());}
    let si=sections.iter().position(|s|s.kind==2).ok_or("missing symtab")?;let sym=&sections[si];
    let strings=sections.get(sym.link).filter(|s|s.kind==3).ok_or("bad strtab")?.bytes;
    if sym.entsize!=24||sym.bytes.len()%24!=0||sym.bytes.len()/24>1024{return Err("symbol table limit".into());}
    let mut symbols=Vec::new();
    for (i,s) in sym.bytes.chunks_exact(24).enumerate(){let n=name(strings,u32(s,0)? as usize)?;let bind=s[4]>>4;let typ=s[4]&15;let sh=u16(s,6)? as usize;let val=uz(u64(s,8)?)?;
        if i==0{symbols.push(Symbol{name:String::new(),defined:false,offset:0,ro:false});continue;}
        if bind!=1||![0,1,2].contains(&typ)||n.is_empty()||s[5]!=0||(sh!=0&&sh!=ti&&Some(sh)!=ri)||sh==ti&&val>=text.bytes.len()||Some(sh)==ri&&val>=ro.len(){return Err("unsupported symbol".into());}
        symbols.push(Symbol{name:n,defined:sh!=0,offset:val,ro:Some(sh)==ri});
    }
    let mut relocs=Vec::new();let mut touched=BTreeSet::new();
    for sec in &sections{if sec.kind==9{return Err("REL unsupported".into());}if sec.kind!=4{continue;}
        let is_ro=Some(sec.info)==ri;
        if (sec.info!=ti&&!is_ro)||sec.link!=si||sec.entsize!=24||sec.bytes.len()%24!=0{return Err("unsupported RELA section".into());}
        for r in sec.bytes.chunks_exact(24){let p=uz(u64(r,0)?)?;let info=u64(r,8)?;let idx=(info>>32) as usize;
            let typ=info as u32;let width=if typ==1{8}else{4};let length=if is_ro{ro.len()}else{text.bytes.len()};
            if ![1,2,4,10,11].contains(&typ)||idx==0||idx>=symbols.len()||p.checked_add(width).ok_or("relocation offset")?>length{return Err("unsupported relocation".into());}
            for x in p..p+width{if !touched.insert((is_ro,x)){return Err("overlapping relocation".into());}}
            relocs.push((is_ro,p,idx,u64(r,16)? as i64,typ));if relocs.len()>4096{return Err("relocation limit".into());}
        }
    }
    Ok(Object{code:text.bytes.to_vec(),align,ro:ro.to_vec(),ro_align,symbols,relocs})
}
pub fn link_many(inputs:&[Vec<u8>])->Result<Vec<u8>>{
    if !(2..=16).contains(&inputs.len()){return Err("object count limit".into());}
    let objects=inputs.iter().map(|b|parse(b)).collect::<Result<Vec<_>>>()?;
    let mut text=Vec::new();let mut ro=Vec::new();let mut bases=Vec::new();let mut defs=BTreeMap::new();
    for o in &objects{
        while text.len()%o.align!=0{text.push(0x90);}while ro.len()%o.ro_align!=0{ro.push(0);}
        let tb=text.len();let rb=ro.len();bases.push((tb,rb));text.extend(&o.code);ro.extend(&o.ro);
        if text.len()+ro.len()>2*1024*1024{return Err("linked image limit".into());}
        for s in &o.symbols{if s.defined&&defs.insert(s.name.clone(),(s.ro,if s.ro{rb+s.offset}else{tb+s.offset})).is_some(){return Err("duplicate global symbol".into());}}
    }
    let (start_ro,start)=*defs.get("_start").ok_or("missing _start")?;if start_ro{return Err("entry not executable".into());}
    let base=0x400000u64;let text_addr=base+4096;let ro_off=(4096+text.len()+4095)&!4095;let ro_addr=base+ro_off as u64;
    let addr=|r:bool,off:usize|if r{ro_addr+off as u64}else{text_addr+off as u64};
    for (o,(tb,rb)) in objects.iter().zip(bases){
        for s in &o.symbols{if !s.name.is_empty()&&!defs.contains_key(&s.name){return Err(format!("unresolved symbol {}",s.name));}}
        for &(r,p,i,a,typ) in &o.relocs{
            let (tr,to)=*defs.get(&o.symbols[i].name).ok_or("unresolved relocation")?;
            let place=if r{rb+p}else{tb+p};let target=addr(tr,to) as i128+a as i128;
            let b=if r{&mut ro}else{&mut text};
            match typ{
                1=>{let v=u64::try_from(target).map_err(|_|"ABS64 overflow")?;b[place..place+8].copy_from_slice(&v.to_le_bytes());},
                2|4=>{let v=i32::try_from(target-addr(r,place) as i128).map_err(|_|"PC32 overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                10=>{let v=u32::try_from(target).map_err(|_|"ABS32 overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                11=>{let v=i32::try_from(target).map_err(|_|"ABS32S overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                _=>return Err("unsupported relocation".into())
            }
        }
    }
    let mut b=vec![0;4096];b.extend(text);let text_size=b.len() as u64;let has_ro=!ro.is_empty();let ro_size=ro.len() as u64;
    if has_ro{b.resize(ro_off,0);b.extend(ro);}
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");p16(&mut b,16,2);p16(&mut b,18,62);p32(&mut b,20,1);
    p64(&mut b,24,text_addr+start as u64);p64(&mut b,32,64);p16(&mut b,52,64);p16(&mut b,54,56);p16(&mut b,56,if has_ro{3}else{2});
    p32(&mut b,64,1);p32(&mut b,68,5);p64(&mut b,80,base);p64(&mut b,88,base);p64(&mut b,96,text_size);p64(&mut b,104,text_size);p64(&mut b,112,4096);
    let mut stack=120;
    if has_ro{p32(&mut b,120,1);p32(&mut b,124,4);p64(&mut b,128,ro_off as u64);p64(&mut b,136,ro_addr);p64(&mut b,144,ro_addr);p64(&mut b,152,ro_size);p64(&mut b,160,ro_size);p64(&mut b,168,4096);stack=176;}
    p32(&mut b,stack,0x6474e551);p32(&mut b,stack+4,6);p64(&mut b,stack+48,16);Ok(b)
}
