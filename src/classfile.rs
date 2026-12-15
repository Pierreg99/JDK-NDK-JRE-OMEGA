//! Narrow, independent JVM classfile reader/writer. Not a general JVM verifier.
use crate::{jre::{self, Op}, Result, MAGIC};
const LIMIT: usize = 262144;
struct Reader<'a> { data: &'a [u8], pos: usize }
impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).ok_or("offset overflow")?;
        let s = self.data.get(self.pos..end).ok_or("truncated classfile")?;
        self.pos = end; Ok(s)
    }
    fn u1(&mut self) -> Result<u8> { Ok(self.take(1)?[0]) }
    fn u2(&mut self) -> Result<u16> { Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap())) }
    fn u4(&mut self) -> Result<u32> { Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap())) }
    fn done(&self) -> bool { self.pos == self.data.len() }
}
#[derive(Debug)]
enum Cp { Empty, Utf(String), Int(i32), Class(u16), Method(u16,u16), Pair(u16,u16), StringRef(u16), Field(u16,u16) }
fn entry(cp: &[Cp], i: u16) -> Result<&Cp> {
    if i == 0 { return Err("zero constant index".into()); }
    cp.get(i as usize).ok_or_else(|| "constant index out of bounds".into())
}
fn utf(cp: &[Cp], i: u16) -> Result<&str> {
    match entry(cp,i)? { Cp::Utf(s) => Ok(s), _ => Err("expected UTF8 constant".into()) }
}
fn class(cp: &[Cp], i: u16) -> Result<&str> {
    match entry(cp,i)? { Cp::Class(n) => utf(cp,*n), _ => Err("expected Class constant".into()) }
}
fn integer(cp: &[Cp], i: u16) -> Result<i32> {
    match entry(cp,i)? { Cp::Int(n) => Ok(*n), _ => Err("expected Integer constant".into()) }
}
fn pool(r: &mut Reader<'_>) -> Result<Vec<Cp>> {
    let count = r.u2()? as usize;
    if !(1..=4096).contains(&count) { return Err("constant pool limit".into()); }
    let mut cp = vec![Cp::Empty];
    for _ in 1..count {
        let e = match r.u1()? {
            1 => { let n = r.u2()? as usize; let b = r.take(n)?;
                if !b.is_ascii() || b.contains(&0) { return Err("only ASCII constant strings supported".into()); }
                Cp::Utf(String::from_utf8(b.to_vec()).map_err(|_| "invalid UTF8")?)
            }
            3 => Cp::Int(r.u4()? as i32),
            7 => Cp::Class(r.u2()?),
            8 => Cp::StringRef(r.u2()?),
            9 => Cp::Field(r.u2()?,r.u2()?),
            10 => Cp::Method(r.u2()?,r.u2()?),
            12 => Cp::Pair(r.u2()?,r.u2()?),
            _ => return Err("unsupported constant pool tag".into()),
        };
        cp.push(e);
    }
    for e in &cp {
        match e {
            Cp::Class(n) => { utf(&cp,*n)?; }
            Cp::StringRef(n) => { utf(&cp,*n)?; }
            Cp::Method(c,p) | Cp::Field(c,p) => { class(&cp,*c)?; if !matches!(entry(&cp,*p)?,Cp::Pair(..)) { return Err("bad method reference".into()); } }
            Cp::Pair(n,d) => { utf(&cp,*n)?; utf(&cp,*d)?; }
            _ => {}
        }
    }
    Ok(cp)
}
fn attrs(r: &mut Reader<'_>, cp: &[Cp]) -> Result<()> {
    for _ in 0..r.u2()? { utf(cp,r.u2()?)?; let n = r.u4()? as usize; r.take(n)?; }
    Ok(())
}
fn lower(code: &[u8], cp: &[Cp], declared: usize) -> Result<Vec<u8>> {
    let mut r = Reader::new(code);
    let mut out = MAGIC.to_vec();
    let mut depth = 0usize;
    while !r.done() {
        let op = r.u1()?;
        let n = match op {
            0x02..=0x08 => Some(op as i32 - 3),
            0x10 => Some(r.u1()? as i8 as i32),
            0x11 => Some(r.u2()? as i16 as i32),
            0x12 => Some(integer(cp,r.u1()? as u16)?),
            0x13 => Some(integer(cp,r.u2()?)?),
            _ => None,
        };
        if let Some(n) = n {
            out.push(1); out.extend(n.to_le_bytes()); depth += 1;
            if depth > declared || depth > 256 { return Err("max_stack exceeded".into()); }
        } else {
            match op {
                0x60 | 0x64 | 0x68 => {
                    if depth < 2 { return Err("JVM stack underflow".into()); }
                    depth -= 1;
                    out.push(match op {0x60=>2,0x64=>3,_=>4});
                }
                0x74 => { if depth < 1 { return Err("JVM stack underflow".into()); } out.push(5); }
                0xac => { if depth != 1 || !r.done() { return Err("invalid ireturn".into()); } out.push(255); }
                _ => return Err(format!("unsupported JVM opcode {op:#x}")),
            }
        }
        if out.len() > crate::MAX_CODE { return Err("lowered code limit".into()); }
    }
    jre::verify(&out)?; Ok(out)
}
pub fn parse_value(data: &[u8]) -> Result<Vec<u8>> {
    if data.len() > LIMIT { return Err("classfile size limit".into()); }
    let mut r = Reader::new(data);
    if r.u4()? != 0xcafebabe || r.u2()? != 0 || !(49..=65).contains(&r.u2()?) { return Err("unsupported classfile header".into()); }
    let cp = pool(&mut r)?;
    let flags = r.u2()?;
    if flags & !0x0031 != 0 || flags & 1 == 0 { return Err("unsupported class flags".into()); }
    class(&cp,r.u2()?)?;
    if class(&cp,r.u2()?)? != "java/lang/Object" { return Err("unsupported superclass".into()); }
    if r.u2()? != 0 || r.u2()? != 0 { return Err("interfaces and fields unsupported".into()); }
    let count = r.u2()?;
    if !(1..=2).contains(&count) { return Err("unsupported method count".into()); }
    let mut value = None; let mut constructor = false;
    for _ in 0..count {
        let flags = r.u2()?; let name = utf(&cp,r.u2()?)?; let desc = utf(&cp,r.u2()?)?;
        let is_value = name == "value" && desc == "()I" && flags == 9;
        if !is_value {
            if name != "<init>" || desc != "()V" || flags != 1 || constructor { return Err("unsupported method".into()); }
            constructor = true;
        }
        let mut found = false;
        for _ in 0..r.u2()? {
            let attr = utf(&cp,r.u2()?)?; let n = r.u4()? as usize;
            let bytes = r.take(n)?;
            if attr != "Code" { continue; }
            if found { return Err("duplicate Code attribute".into()); } found = true;
            let mut c = Reader::new(bytes);
            let max_stack = c.u2()? as usize; let locals = c.u2()?;
            let len = c.u4()? as usize;
            if len == 0 || len > 65535 { return Err("invalid Code length".into()); }
            let code = c.take(len)?;
            if c.u2()? != 0 { return Err("exception handlers unsupported".into()); }
            attrs(&mut c,&cp)?;
            if !c.done() { return Err("trailing Code bytes".into()); }
            if is_value {
                if locals != 0 || value.is_some() { return Err("unsupported locals or duplicate value".into()); }
                value = Some(lower(code,&cp,max_stack)?);
            } else {
                // Accept only javac's trivial Object constructor; never execute it.
                if max_stack != 1 || locals != 1 || code.len() != 5 || code[0] != 0x2a || code[1] != 0xb7 || code[4] != 0xb1 { return Err("unsupported constructor".into()); }
                match entry(&cp,u16::from_be_bytes([code[2],code[3]]))? {
                    Cp::Method(cl,p) if class(&cp,*cl)? == "java/lang/Object" => {
                        match entry(&cp,*p)? { Cp::Pair(n,d) if utf(&cp,*n)? == "<init>" && utf(&cp,*d)? == "()V" => {}, _ => return Err("invalid constructor reference".into()) }
                    }
                    _ => return Err("invalid constructor reference".into()),
                }
            }
        }
        if !found { return Err("missing Code attribute".into()); }
    }
    attrs(&mut r,&cp)?;
    if !r.done() { return Err("trailing class bytes".into()); }
    value.ok_or_else(|| "missing public static int value()".into())
}
fn u2(b: &mut Vec<u8>,n:u16) { b.extend(n.to_be_bytes()); }
fn u4(b: &mut Vec<u8>,n:u32) { b.extend(n.to_be_bytes()); }
fn utf_out(b:&mut Vec<u8>,s:&str) { b.push(1); u2(b,s.len() as u16); b.extend(s.as_bytes()); }
pub fn emit(name: &str, ombc: &[u8]) -> Result<Vec<u8>> {
    if name.is_empty() || name.len()>128 || !name.as_bytes()[0].is_ascii_alphabetic() ||
        !name.bytes().all(|b| b.is_ascii_alphanumeric() || b==b'_') { return Err("unsupported class name".into()); }
    let ops = jre::verify(ombc)?;
    let mut constants = Vec::<i32>::new(); let mut code = Vec::new();
    let mut depth=0u16; let mut max=0u16;
    for op in ops {
        match op {
            Op::Push(n) => {
                if (-1..=5).contains(&n) { code.push((n+3) as u8); }
                else if let Ok(v)=i8::try_from(n) { code.extend([0x10,v as u8]); }
                else if let Ok(v)=i16::try_from(n) { code.push(0x11); code.extend(v.to_be_bytes()); }
                else {
                    let idx = match constants.iter().position(|v|*v==n) { Some(i)=>i, None=>{ if constants.len()>=4088 { return Err("constant pool limit".into()); } constants.push(n); constants.len()-1 } };
                    code.push(0x13); u2(&mut code,(8+idx) as u16);
                }
                depth+=1; max=max.max(depth);
            }
            Op::Add | Op::Sub | Op::Mul => { depth-=1; code.push(match op {Op::Add=>0x60,Op::Sub=>0x64,_=>0x68}); }
            Op::Neg => code.push(0x74),
            Op::Return => code.push(0xac),
        }
    }
    if code.len()>65535 { return Err("JVM Code limit".into()); }
    let mut b=Vec::new(); u4(&mut b,0xcafebabe); u2(&mut b,0); u2(&mut b,49);
    u2(&mut b,(8+constants.len()) as u16);
    utf_out(&mut b,name); b.push(7); u2(&mut b,1);
    utf_out(&mut b,"java/lang/Object"); b.push(7); u2(&mut b,3);
    utf_out(&mut b,"value"); utf_out(&mut b,"()I"); utf_out(&mut b,"Code");
    for n in constants { b.push(3); u4(&mut b,n as u32); }
    for n in [0x0021,2,4,0,0,1,9,5,6,1,7] { u2(&mut b,n); }
    u4(&mut b,(12+code.len()) as u32); u2(&mut b,max); u2(&mut b,0);
    u4(&mut b,code.len() as u32); b.extend(code); u2(&mut b,0); u2(&mut b,0);
    u2(&mut b,0);
    Ok(b)
}

mod extended;
pub use extended::{execute,verify_extended};
