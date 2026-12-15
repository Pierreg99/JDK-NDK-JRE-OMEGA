//! Separate runtime integer-local IR for one-argument C functions.
//! No native lowering yet. Arithmetic is checked rather than silently overflowing.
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
