//! Structural StackMapTable validation for category-one integer/reference frames.
//! Does not prove control-flow type consistency.
use super::*;
fn ty(r:&mut Reader<'_>,cp:&[Cp],code:&[u8])->Result<()> {
    match r.u1()? {0|1|5|6=>Ok(()),7=>{class(cp,r.u2()?)?;Ok(())},8=>{let i=r.u2()? as usize;if code.get(i)!=Some(&0xbb){return Err("invalid uninitialized offset".into());}Ok(())},_=>Err("unsupported verification type".into())}
}
pub(super) fn check(data:&[u8],cp:&[Cp],code:&[u8],args:usize,locals:usize,max:usize)->Result<Vec<usize>>{
    let mut r=Reader::new(data);let count=r.u2()? as usize;if count>code.len(){return Err("frame count limit".into());}
    let mut n= args;let mut prev=-1i64;let mut offsets=Vec::new();
    for _ in 0..count {
        let t=r.u1()?;let (delta,s)=match t{
            0..=63=>(t as usize,0),
            64..=127=>{ty(&mut r,cp,code)?;((t-64) as usize,1)},
            247=>{let d=r.u2()? as usize;ty(&mut r,cp,code)?;(d,1)},
            248..=250=>{n=n.checked_sub((251-t) as usize).ok_or("stackmap chop underflow")?;(r.u2()? as usize,0)},
            251=>(r.u2()? as usize,0),
            252..=254=>{let d=r.u2()? as usize;for _ in 0..t-251{ty(&mut r,cp,code)?;}n+=(t-251) as usize;(d,0)},
            255=>{let d=r.u2()? as usize;n=r.u2()? as usize;if n>locals{return Err("stackmap locals limit".into());}for _ in 0..n{ty(&mut r,cp,code)?;}let s=r.u2()? as usize;if s>max{return Err("stackmap stack limit".into());}for _ in 0..s{ty(&mut r,cp,code)?;}(d,s)},
            _=>return Err("reserved stackmap tag".into())
        };
        prev+=delta as i64+1;if prev>=code.len() as i64||n>locals||s>max{return Err("stackmap bounds".into());}offsets.push(prev as usize);
    }
    if !r.done(){return Err("trailing stackmap bytes".into());}Ok(offsets)
}
