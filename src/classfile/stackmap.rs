//! Decode category-one StackMapTable types for comparison with inferred frames.
use super::*;
use super::Arg;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub(super) enum Type{Top,Int,Ref,Uninit(usize),UninitThis}
pub(super) struct Frame{pub pc:usize,pub locals:Vec<Type>,pub stack:Vec<Type>}
fn ty(r:&mut Reader<'_>,cp:&[Cp],code:&[u8])->Result<Type>{
    match r.u1()?{0=>Ok(Type::Top),1=>Ok(Type::Int),5=>Ok(Type::Ref),6=>Ok(Type::UninitThis),7=>{class(cp,r.u2()?)?;Ok(Type::Ref)},8=>{let i=r.u2()? as usize;if code.get(i)!=Some(&0xbb){return Err("invalid uninitialized offset".into());}Ok(Type::Uninit(i))},_=>Err("unsupported verification type".into())}
}
pub(super) fn check(data:&[u8],cp:&[Cp],code:&[u8],args:&[Arg],locals:usize,max:usize,ctor:bool)->Result<Vec<Frame>>{
    let mut r=Reader::new(data);let count=r.u2()? as usize;if count>code.len(){return Err("frame count limit".into());}
    let mut l=args.iter().map(|a|if *a==Arg::Int{Type::Int}else{Type::Ref}).collect::<Vec<_>>();if ctor{l=vec![Type::UninitThis];}
    let mut prev=-1i64;let mut frames=Vec::new();
    for _ in 0..count{let t=r.u1()?;let mut s=Vec::new();let d=match t{
        0..=63=>t as usize,
        64..=127=>{s.push(ty(&mut r,cp,code)?);(t-64) as usize},
        247=>{let d=r.u2()? as usize;s.push(ty(&mut r,cp,code)?);d},
        248..=250=>{let n=l.len().checked_sub((251-t) as usize).ok_or("stackmap chop underflow")?;l.truncate(n);r.u2()? as usize},
        251=>r.u2()? as usize,
        252..=254=>{let d=r.u2()? as usize;for _ in 0..t-251{l.push(ty(&mut r,cp,code)?);}d},
        255=>{let d=r.u2()? as usize;let n=r.u2()? as usize;if n>locals{return Err("stackmap locals limit".into());}l.clear();for _ in 0..n{l.push(ty(&mut r,cp,code)?);}let n=r.u2()? as usize;if n>max{return Err("stackmap stack limit".into());}for _ in 0..n{s.push(ty(&mut r,cp,code)?);}d},
        _=>return Err("reserved stackmap tag".into())};
        prev+=d as i64+1;if prev>=code.len() as i64||l.len()>locals||s.len()>max{return Err("stackmap bounds".into());}
        frames.push(Frame{pc:prev as usize,locals:l.clone(),stack:s});
    }
    if !r.done(){return Err("trailing stackmap bytes".into());}Ok(frames)
}
