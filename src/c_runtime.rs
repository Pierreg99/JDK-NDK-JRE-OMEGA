//! Separate runtime integer-local IR for one-argument C functions.
//! Interpreter checks signed overflow; native C lowering uses the defined-input C contract.
use crate::{jdk::tokenize,Result};
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug)]enum Op{Push(i32),Load(usize),Store(usize),Add,Sub,Mul,Neg,Ret}
pub struct Program{ops:Vec<Op>,slots:usize}
struct P<'a>{t:Vec<&'a str>,i:usize,vars:BTreeMap<&'a str,usize>,ops:Vec<Op>}
impl<'a>P<'a>{
fn peek(&self)->Option<&'a str>{self.t.get(self.i).copied()}
fn next(&mut self)->Result<&'a str>{let t=self.peek().ok_or("unexpected end")?;self.i+=1;Ok(t)}
fn expect(&mut self,t:&str)->Result<()>{if self.next()?==t{Ok(())}else{Err(format!("expected {t}"))}}
fn expr(&mut self,d:usize)->Result<()>{if d>64{return Err("nesting limit".into());}self.term(d)?;while let Some(op @ ("+"|"-"))=self.peek(){self.i+=1;self.term(d)?;self.ops.push(if op=="+"{Op::Add}else{Op::Sub});}Ok(())}
fn term(&mut self,d:usize)->Result<()>{self.atom(d)?;while self.peek()==Some("*"){self.i+=1;self.atom(d)?;self.ops.push(Op::Mul);}Ok(())}
fn atom(&mut self,d:usize)->Result<()>{if d>64{return Err("nesting limit".into());}let t=self.next()?;match t{
"("=>{self.expr(d+1)?;self.expect(")")?;},"-"=>{self.atom(d+1)?;self.ops.push(Op::Neg);},
_=>{if t.bytes().all(|b|b.is_ascii_digit()){if t.len()>1&&t.starts_with('0'){return Err("octal unsupported".into());}self.ops.push(Op::Push(t.parse().map_err(|_|"integer literal")?));}else{self.ops.push(Op::Load(*self.vars.get(t).ok_or("unknown variable")?));}}
}Ok(())}
}
pub fn compile(src:&str)->Result<Program>{
if src.contains("--")||src.contains("++"){return Err("increment/decrement unsupported".into());}
let mut p=P{t:tokenize(src)?,i:0,vars:BTreeMap::new(),ops:Vec::new()};
for t in ["int","omega_value","(","int","input",")","{"]{p.expect(t)?;}p.vars.insert("input",0);
while p.peek()!=Some("return"){
let decl=p.peek()==Some("int");if decl{p.i+=1;}let n=p.next()?;
if !n.starts_with("v_")||n.len()<3||!n.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("local names must begin v_".into());}
let slot=if decl{if p.vars.contains_key(n)||p.vars.len()>=64{return Err("duplicate or excessive locals".into());}p.vars.len()}else{*p.vars.get(n).ok_or("unknown local")?};
p.expect("=")?;p.expr(0)?;p.expect(";")?;p.ops.push(Op::Store(slot));if decl{p.vars.insert(n,slot);}
}
p.expect("return")?;p.expr(0)?;p.expect(";")?;p.expect("}")?;if p.peek().is_some(){return Err("trailing tokens".into());}p.ops.push(Op::Ret);Ok(Program{ops:p.ops,slots:p.vars.len()})
}
fn pop(s:&mut Vec<i32>)->Result<i32>{s.pop().ok_or_else(||"stack underflow".into())}
impl Program{pub fn run(&self,input:i32)->Result<i32>{let mut l=vec![None;self.slots];l[0]=Some(input);let mut s=Vec::new();
for op in &self.ops{match *op{Op::Push(n)=>s.push(n),Op::Load(i)=>s.push(l[i].ok_or("uninitialized local")?),Op::Store(i)=>l[i]=Some(pop(&mut s)?),Op::Neg=>{let n=pop(&mut s)?;s.push(n.checked_neg().ok_or("C signed overflow")?);},Op::Ret=>{let n=pop(&mut s)?;if !s.is_empty(){return Err("invalid return".into());}return Ok(n);},_=>{let b=pop(&mut s)?;let a=pop(&mut s)?;s.push(match op{Op::Add=>a.checked_add(b),Op::Sub=>a.checked_sub(b),Op::Mul=>a.checked_mul(b),_=>None}.ok_or("C signed overflow")?);}}if s.len()>256{return Err("stack limit".into());}}Err("missing return".into())}}

impl Program{
    /// System V x86-64 leaf function, one int argument in EDI.
    /// Signed overflow is outside the native C contract (as in ISO C).
    pub fn emit_x86_64(&self)->Result<Vec<u8>>{
        let frame=((self.slots*4+15)/16*16) as u32;
        let mut b=vec![0x55,0x48,0x89,0xe5,0x48,0x81,0xec];b.extend(frame.to_le_bytes());b.extend([0x89,0x7d,0xfc]);
        let disp=|i:usize|(-4i32*(i as i32+1)).to_le_bytes();
        let mut depth=0usize;
        for op in &self.ops{match *op{
            Op::Push(n)=>{b.push(0x68);b.extend(n.to_le_bytes());depth+=1;},
            Op::Load(i)=>{b.extend([0x8b,0x85]);b.extend(disp(i));b.push(0x50);depth+=1;},
            Op::Store(i)=>{depth=depth.checked_sub(1).ok_or("native stack")?;b.extend([0x58,0x89,0x85]);b.extend(disp(i));},
            Op::Neg=>{if depth<1{return Err("native stack".into());}b.extend([0x58,0xf7,0xd8,0x50]);},
            Op::Add|Op::Sub|Op::Mul=>{if depth<2{return Err("native stack".into());}depth-=1;b.extend([0x59,0x58]);match op{Op::Add=>b.extend([0x01,0xc8]),Op::Sub=>b.extend([0x29,0xc8]),_=>b.extend([0x0f,0xaf,0xc1])};b.push(0x50);},
            Op::Ret=>{if depth!=1{return Err("native return stack".into());}b.extend([0x58,0xc9,0xc3]);return Ok(b);}
        }if depth>256{return Err("native stack limit".into());}}Err("missing return".into())
    }
}

impl Program{
    /// AAPCS64 runtime locals; W0 argument and return, X9 fixed frame base.
    pub fn emit_aarch64(&self)->Result<Vec<u8>>{
        let frame=((self.slots*4+15)/16*16) as u32;
        let mut b=Vec::new();fn w(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes());}
        w(&mut b,0xd10003ff|(frame<<10));w(&mut b,0x910003e9);w(&mut b,0xb9000120);
        let mut depth=0usize;
        for op in &self.ops{match *op{
            Op::Push(n)=>{let n=n as u32;w(&mut b,0x52800000|((n&0xffff)<<5));w(&mut b,0x72a00000|((n>>16)<<5));w(&mut b,0xb81f0fe0);depth+=1;},
            Op::Load(i)=>{w(&mut b,0xb9400120|((i as u32)<<10));w(&mut b,0xb81f0fe0);depth+=1;},
            Op::Store(i)=>{depth=depth.checked_sub(1).ok_or("native stack")?;w(&mut b,0xb84107e0);w(&mut b,0xb9000120|((i as u32)<<10));},
            Op::Neg=>{if depth<1{return Err("native stack".into());}w(&mut b,0xb84107e0);w(&mut b,0x4b0003e0);w(&mut b,0xb81f0fe0);},
            Op::Add|Op::Sub|Op::Mul=>{if depth<2{return Err("native stack".into());}depth-=1;w(&mut b,0xb84107e1);w(&mut b,0xb84107e0);w(&mut b,match op{Op::Add=>0x0b010000,Op::Sub=>0x4b010000,_=>0x1b017c00});w(&mut b,0xb81f0fe0);},
            Op::Ret=>{if depth!=1{return Err("native return stack".into());}w(&mut b,0xb84107e0);w(&mut b,0x910003ff|(frame<<10));w(&mut b,0xd65f03c0);return Ok(b);}
        }if depth>256{return Err("native stack limit".into());}}Err("missing return".into())
    }
}
