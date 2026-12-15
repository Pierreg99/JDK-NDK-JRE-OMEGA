//! Constant-evaluated local int declarations and assignments, no runtime C stack yet.
use crate::{Result,MAGIC};
use std::collections::BTreeMap;
struct P<'a>{t:Vec<&'a str>,i:usize,vars:BTreeMap<&'a str,i32>}
impl<'a>P<'a>{
    fn peek(&self)->Option<&'a str>{self.t.get(self.i).copied()}
    fn next(&mut self)->Result<&'a str>{let t=self.peek().ok_or("unexpected end")?;self.i+=1;Ok(t)}
    fn expect(&mut self,t:&str)->Result<()>{if self.next()?==t{Ok(())}else{Err(format!("expected {t}"))}}
    fn expr(&mut self,d:usize)->Result<i32>{if d>64{return Err("nesting limit".into());}
        let mut a=self.term(d)?;
        while let Some(op @ ("+"|"-"))=self.peek(){self.i+=1;let b=self.term(d)?;a=if op=="+"{a.checked_add(b)}else{a.checked_sub(b)}.ok_or("C signed overflow")?;}Ok(a)}
    fn term(&mut self,d:usize)->Result<i32>{let mut a=self.atom(d)?;while self.peek()==Some("*"){self.i+=1;a=a.checked_mul(self.atom(d)?).ok_or("C signed overflow")?;}Ok(a)}
    fn atom(&mut self,d:usize)->Result<i32>{if d>64{return Err("nesting limit".into());}let t=self.next()?;
        match t {"("=>{let n=self.expr(d+1)?;self.expect(")")?;Ok(n)},"-"=>self.atom(d+1)?.checked_neg().ok_or_else(||"C signed overflow".into()),
        _=>{if t.bytes().all(|b|b.is_ascii_digit()){t.parse().map_err(|_|"invalid literal".into())}else{self.vars.get(t).copied().ok_or_else(||"unknown local".into())}}}}
}
fn valid(t:&str)->bool{!t.is_empty()&&(t.as_bytes()[0].is_ascii_alphabetic()||t.as_bytes()[0]==b'_')&&t.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!["int","void","return","if","else","while","for","switch","static","const","break","continue","char","long","short","float","double","unsigned","signed","struct","union","enum","auto","register","extern","volatile","restrict","sizeof","typedef","goto","do","case","default","inline","_Bool","_Atomic","_Complex","_Generic","_Alignas","_Alignof","_Static_assert","_Noreturn","_Thread_local"].contains(&t)}
pub(super) fn compile(t:Vec<&str>)->Result<Vec<u8>>{
    if t.iter().any(|s|s.len()>1&&s.as_bytes()[0]==b'0'&&s.bytes().all(|b|b.is_ascii_digit())){return Err("octal unsupported".into());}
    let mut p=P{t,i:0,vars:BTreeMap::new()};
    for s in ["int","omega_value","(","void",")","{"]{p.expect(s)?;}
    while p.peek()!=Some("return"){
        let declare=p.peek()==Some("int");if declare{p.i+=1;}
        let name=p.next()?;if !valid(name){return Err("invalid local name".into());}
        if declare==p.vars.contains_key(name){return Err("duplicate declaration or unknown assignment".into());}
        p.expect("=")?;let n=p.expr(0)?;p.expect(";")?;p.vars.insert(name,n);
        if p.vars.len()>64{return Err("local count limit".into());}
    }
    p.expect("return")?;let n=p.expr(0)?;p.expect(";")?;p.expect("}")?;
    if p.peek().is_some(){return Err("trailing tokens".into());}
    let mut out=MAGIC.to_vec();out.push(1);out.extend(n.to_le_bytes());out.push(255);Ok(out)
}
