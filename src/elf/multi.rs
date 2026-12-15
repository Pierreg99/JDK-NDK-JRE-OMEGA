//! Restricted ELF64 linker with text/rodata/data/bss and selected x86-64 relocations.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
fn read(b:&[u8],p:usize,n:usize)->Result<&[u8]>{b.get(p..p.checked_add(n).ok_or("offset overflow")?).ok_or_else(||"truncated ELF".into())}
fn u16(b:&[u8],p:usize)->Result<u16>{Ok(u16::from_le_bytes(read(b,p,2)?.try_into().unwrap()))}
fn u32(b:&[u8],p:usize)->Result<u32>{Ok(u32::from_le_bytes(read(b,p,4)?.try_into().unwrap()))}
fn u64(b:&[u8],p:usize)->Result<u64>{Ok(u64::from_le_bytes(read(b,p,8)?.try_into().unwrap()))}
fn uz(n:u64)->Result<usize>{usize::try_from(n).map_err(|_|"ELF width".into())}
fn name(b:&[u8],p:usize)->Result<String>{let s=b.get(p..).ok_or("string offset")?;let n=s.iter().position(|&x|x==0).ok_or("unterminated name")?;if n>128||!s[..n].is_ascii(){return Err("symbol name limit".into());}Ok(String::from_utf8(s[..n].to_vec()).map_err(|_|"name encoding")?)}
struct Section<'a>{kind:u32,flags:u64,link:usize,info:usize,align:usize,entsize:usize,size:usize,bytes:&'a[u8],name:String}
struct Symbol{name:String,defined:bool,offset:usize,region:usize}
struct Object{code:Vec<u8>,align:usize,ro:Vec<u8>,ro_align:usize,data:Vec<u8>,data_align:usize,bss:usize,bss_align:usize,symbols:Vec<Symbol>,relocs:Vec<(usize,usize,usize,i64,u32)>}
fn parse(b:&[u8])->Result<Object>{
    if b.len()>262144||read(b,0,7)?!=b"\x7fELF\x02\x01\x01"||u16(b,16)?!=1||u16(b,18)?!=62||u32(b,20)?!=1||u16(b,58)?!=64{return Err("unsupported ELF header".into());}
    let off=uz(u64(b,40)?)?;let count=u16(b,60)? as usize;let names=u16(b,62)? as usize;
    if !(1..=64).contains(&count)||names>=count{return Err("section limit".into());}
    let headers=read(b,off,count*64)?;
    let raw=|i:usize|->Result<&[u8]>{let h=read(headers,i*64,64)?;read(b,uz(u64(h,24)?)?,uz(u64(h,32)?)?)};
    let st=raw(names)?;let mut sections=Vec::new();
    for i in 0..count{let h=read(headers,i*64,64)?;let kind=u32(h,4)?;let flags=u64(h,8)?;let len=uz(u64(h,32)?)?;
        if kind==8&&len>262144{return Err("NOBITS size limit".into());}
        let data=if kind==8{&[][..]}else{raw(i)?};let n=name(st,u32(h,0)? as usize)?;
        if flags&2!=0&&n!=".text"&&n!=".rodata"&&n!=".data"&&n!=".bss"&&len!=0{return Err("unsupported allocatable section".into());}
        sections.push(Section{kind,flags,link:u32(h,40)? as usize,info:u32(h,44)? as usize,align:uz(u64(h,48)?)?,entsize:uz(u64(h,56)?)?,size:len,bytes:data,name:n});
    }
    let ti=sections.iter().position(|s|s.name==".text"&&s.kind==1&&s.flags==6).ok_or("missing text")?;
    let text=&sections[ti];let align=text.align.max(1);if !align.is_power_of_two()||align>4096||text.bytes.is_empty(){return Err("text alignment/size".into());}
    let ri=sections.iter().position(|s|s.name==".rodata"&&s.kind==1&&s.flags==2);
    if sections.iter().filter(|s|s.name==".rodata").count()>usize::from(ri.is_some()){return Err("unsupported rodata layout".into());}
    let (ro,ro_align)=ri.map(|i|(sections[i].bytes,sections[i].align.max(1))).unwrap_or((&[][..],1));
    if !ro_align.is_power_of_two()||ro_align>4096{return Err("rodata alignment".into());}
    let di=sections.iter().position(|s|s.name==".data"&&s.kind==1&&s.flags==3);
    if sections.iter().filter(|s|s.name==".data").count()>usize::from(di.is_some()){return Err("unsupported data layout".into());}
    let (data,data_align)=di.map(|i|(sections[i].bytes,sections[i].align.max(1))).unwrap_or((&[][..],1));
    if !data_align.is_power_of_two()||data_align>4096{return Err("data alignment".into());}
    if sections.iter().filter(|s|s.name==".text").count()!=1{return Err("duplicate text".into());}
    let bi=sections.iter().position(|s|s.name==".bss"&&s.kind==8&&s.flags==3);
    if sections.iter().filter(|s|s.name==".bss").count()>usize::from(bi.is_some()){return Err("unsupported bss layout".into());}
    let (bss,bss_align)=bi.map(|i|(sections[i].size,sections[i].align.max(1))).unwrap_or((0,1));
    if !bss_align.is_power_of_two()||bss_align>4096{return Err("bss alignment".into());}
    let region=|i:usize|if Some(i)==ri{1}else if Some(i)==di{2}else if Some(i)==bi{3}else{0};
    let si=sections.iter().position(|s|s.kind==2).ok_or("missing symtab")?;let sym=&sections[si];
    let strings=sections.get(sym.link).filter(|s|s.kind==3).ok_or("bad strtab")?.bytes;
    if sym.entsize!=24||sym.bytes.len()%24!=0||sym.bytes.len()/24>1024{return Err("symbol table limit".into());}
    let mut symbols=Vec::new();
    for (i,s) in sym.bytes.chunks_exact(24).enumerate(){let n=name(strings,u32(s,0)? as usize)?;let bind=s[4]>>4;let typ=s[4]&15;let sh=u16(s,6)? as usize;let val=uz(u64(s,8)?)?;
        if i==0{symbols.push(Symbol{name:String::new(),defined:false,offset:0,region:0});continue;}
        if bind!=1||![0,1,2].contains(&typ)||n.is_empty()||s[5]!=0||(sh!=0&&sh!=ti&&Some(sh)!=ri&&Some(sh)!=di&&Some(sh)!=bi)||sh==ti&&val>=text.bytes.len()||Some(sh)==ri&&val>=ro.len()||Some(sh)==di&&val>=data.len()||Some(sh)==bi&&val>=bss{return Err("unsupported symbol".into());}
        symbols.push(Symbol{name:n,defined:sh!=0,offset:val,region:region(sh)});
    }
    let mut relocs=Vec::new();let mut touched=BTreeSet::new();
    for sec in &sections{if sec.kind==9{return Err("REL unsupported".into());}if sec.kind!=4{continue;}
        let region=region(sec.info);
        if (sec.info!=ti&&region==0)||region==3||sec.link!=si||sec.entsize!=24||sec.bytes.len()%24!=0{return Err("unsupported RELA section".into());}
        for r in sec.bytes.chunks_exact(24){let p=uz(u64(r,0)?)?;let info=u64(r,8)?;let idx=(info>>32) as usize;
            let typ=info as u32;let width=if typ==1{8}else{4};let length=[text.bytes.len(),ro.len(),data.len()][region];
            if ![1,2,4,10,11].contains(&typ)||idx==0||idx>=symbols.len()||p.checked_add(width).ok_or("relocation offset")?>length{return Err("unsupported relocation".into());}
            for x in p..p+width{if !touched.insert((region,x)){return Err("overlapping relocation".into());}}
            relocs.push((region,p,idx,u64(r,16)? as i64,typ));if relocs.len()>4096{return Err("relocation limit".into());}
        }
    }
    Ok(Object{code:text.bytes.to_vec(),align,ro:ro.to_vec(),ro_align,data:data.to_vec(),data_align,bss,bss_align,symbols,relocs})
}
pub fn link_many(inputs:&[Vec<u8>])->Result<Vec<u8>>{
    if !(2..=16).contains(&inputs.len()){return Err("object count limit".into());}
    let objects=inputs.iter().map(|b|parse(b)).collect::<Result<Vec<_>>>()?;
    let mut image:[Vec<u8>;3]=std::array::from_fn(|_|Vec::new());let mut bss_size=0usize;let mut bases=Vec::new();let mut defs=BTreeMap::new();
    for o in &objects{
        let mut b=[0usize;4];
        for (i,(bytes,align)) in [(&o.code,o.align),(&o.ro,o.ro_align),(&o.data,o.data_align)].into_iter().enumerate(){
            if !bytes.is_empty(){while image[i].len()%align!=0{image[i].push(if i==0{0x90}else{0});}}
            b[i]=image[i].len();image[i].extend(bytes);
        }
        if o.bss!=0{bss_size=(bss_size+o.bss_align-1)&!(o.bss_align-1);}
        b[3]=bss_size;bss_size+=o.bss;
        bases.push(b);
        if image.iter().map(Vec::len).sum::<usize>()+bss_size>2*1024*1024{return Err("linked image limit".into());}
        for s in &o.symbols{if s.defined&&defs.insert(s.name.clone(),(s.region,b[s.region]+s.offset)).is_some(){return Err("duplicate global symbol".into());}}
    }
    let (start_region,start)=*defs.get("_start").ok_or("missing _start")?;if start_region!=0{return Err("entry not executable".into());}
    let base=0x400000u64;let mut offs=[4096usize;4];
    for i in 1..4{offs[i]=(offs[i-1]+image[i-1].len()+4095)&!4095;}
    let addr=|r:usize,off:usize|base+offs[r] as u64+off as u64;
    for (o,bases) in objects.iter().zip(bases){
        for s in &o.symbols{if !s.name.is_empty()&&!defs.contains_key(&s.name){return Err(format!("unresolved symbol {}",s.name));}}
        for &(r,p,i,a,typ) in &o.relocs{
            let (tr,to)=*defs.get(&o.symbols[i].name).ok_or("unresolved relocation")?;
            let place=bases[r]+p;let target=addr(tr,to) as i128+a as i128;let b=&mut image[r];
            match typ{
                1=>{let v=u64::try_from(target).map_err(|_|"ABS64 overflow")?;b[place..place+8].copy_from_slice(&v.to_le_bytes());},
                2|4=>{let v=i32::try_from(target-addr(r,place) as i128).map_err(|_|"PC32 overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                10=>{let v=u32::try_from(target).map_err(|_|"ABS32 overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                11=>{let v=i32::try_from(target).map_err(|_|"ABS32S overflow")?;b[place..place+4].copy_from_slice(&v.to_le_bytes());},
                _=>return Err("unsupported relocation".into())
            }
        }
    }
    let mut b=vec![0;4096];let mut ph=64;
    for i in 0..3{
        if image[i].is_empty(){continue;}
        b.resize(offs[i],0);b.extend(&image[i]);
        let off=if i==0{0}else{offs[i] as u64};let size=if i==0{b.len() as u64}else{image[i].len() as u64};
        p32(&mut b,ph,1);p32(&mut b,ph+4,[5,4,6][i]);p64(&mut b,ph+8,off);p64(&mut b,ph+16,base+off);p64(&mut b,ph+24,base+off);p64(&mut b,ph+32,size);p64(&mut b,ph+40,size);p64(&mut b,ph+48,4096);ph+=56;
    }
    if bss_size!=0{
        // A separate zero-file-size RW PT_LOAD is demand-zeroed by the Linux loader.
        b.resize(offs[3],0);let off=offs[3] as u64;
        p32(&mut b,ph,1);p32(&mut b,ph+4,6);p64(&mut b,ph+8,off);p64(&mut b,ph+16,base+off);p64(&mut b,ph+24,base+off);p64(&mut b,ph+40,bss_size as u64);p64(&mut b,ph+48,4096);ph+=56;
    }
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");p16(&mut b,16,2);p16(&mut b,18,62);p32(&mut b,20,1);
    p64(&mut b,24,addr(0,start));p64(&mut b,32,64);p16(&mut b,52,64);p16(&mut b,54,56);p16(&mut b,56,((ph-64)/56+1) as u16);
    p32(&mut b,ph,0x6474e551);p32(&mut b,ph+4,6);p64(&mut b,ph+48,16);Ok(b)
}
