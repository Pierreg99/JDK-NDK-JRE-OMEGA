//! Bounded category-one abstract interpretation, independent of StackMapTable types.
use super::{Ins,Method,Result,stackmap,Arg};
use std::collections::VecDeque;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]enum Ty{Top,Int,Ref,Uninit(usize,bool)}
#[derive(Clone,PartialEq,Eq)]struct Frame{locals:Vec<Ty>,stack:Vec<Ty>}
fn pop(f:&mut Frame)->Result<Ty>{f.stack.pop().ok_or_else(||"flow stack underflow".into())}
fn need(f:&mut Frame,t:Ty)->Result<()>{if pop(f)?!=t{return Err("flow operand type".into());}Ok(())}
fn replace(f:&mut Frame,old:Ty){for v in f.locals.iter_mut().chain(f.stack.iter_mut()){if *v==old{*v=Ty::Ref;}}}
pub(super) fn check(m:&Method,code:&[(usize,Ins)],methods:&[Method])->Result<()>{
    if code.is_empty(){return Err("empty flow".into());}
    let mut initial=Frame{locals:vec![Ty::Top;m.locals],stack:Vec::new()};
    for (i,a) in m.args.iter().enumerate(){initial.locals[i]=if *a==Arg::Int{Ty::Int}else{Ty::Ref};}
    let mut states=vec![None;code.len()];states[0]=Some(constrain(initial,m.frames.iter().find(|f|f.pc==0))?);
    let mut queue=VecDeque::from([0usize]);let mut budget=100_000usize;
    while let Some(i)=queue.pop_front(){budget=budget.checked_sub(1).ok_or("flow budget")?;let mut f=states[i].clone().ok_or("missing flow")?;
        let (pc,op)=code[i];let before=f.clone();let mut targets=Vec::new();let mut fall=true;
        match op{
            Ins::Push(_)=>f.stack.push(Ty::Int),Ins::Null=>f.stack.push(Ty::Ref),
            Ins::Load(n)=>{if f.locals[n]!=Ty::Int{return Err("flow int local".into());}f.stack.push(Ty::Int);},
            Ins::ALoad(n)=>{if f.locals[n]!=Ty::Ref{return Err("flow ref local".into());}f.stack.push(Ty::Ref);},
            Ins::Store(n)=>{need(&mut f,Ty::Int)?;f.locals[n]=Ty::Int;},
            Ins::AStore(n)=>{need(&mut f,Ty::Ref)?;f.locals[n]=Ty::Ref;},
            Ins::Inc(n,_)=>{if f.locals[n]!=Ty::Int{return Err("flow iinc local".into());}},
            Ins::Math(_)=>{need(&mut f,Ty::Int)?;need(&mut f,Ty::Int)?;f.stack.push(Ty::Int);},
            Ins::Neg=>{need(&mut f,Ty::Int)?;f.stack.push(Ty::Int);},
            Ins::Jump(t)=>{targets.push(t);fall=false;},
            Ins::If(tag,t)=>{need(&mut f,Ty::Int)?;if tag>=0x9f{need(&mut f,Ty::Int)?;}targets.push(t);},
            Ins::IfNull(_,t)=>{need(&mut f,Ty::Ref)?;targets.push(t);},
            Ins::Call(n)=>{for a in methods[n].args.iter().rev(){need(&mut f,if *a==Arg::Int{Ty::Int}else{Ty::Ref})?;}f.stack.push(Ty::Int);},
            Ins::New(k)=>{let ty=Ty::Uninit(pc,k);if f.stack.contains(&ty)||f.locals.contains(&ty){return Err("flow repeated uninitialized allocation".into());}f.stack.push(ty);},
            Ins::Dup=>{let v=*f.stack.last().ok_or("flow dup underflow")?;f.stack.push(v);},
            Ins::Init(k)=>{let v=pop(&mut f)?;if !matches!(v,Ty::Uninit(_,x) if x==k){return Err("flow constructor receiver".into());}replace(&mut f,v);},
            Ins::Get(_)=>{need(&mut f,Ty::Ref)?;f.stack.push(Ty::Int);},
            Ins::Put(_)=>{need(&mut f,Ty::Int)?;need(&mut f,Ty::Ref)?;},
            Ins::GetRef(_)=>{need(&mut f,Ty::Ref)?;f.stack.push(Ty::Ref);},
            Ins::PutRef(_)=>{need(&mut f,Ty::Ref)?;need(&mut f,Ty::Ref)?;},
            Ins::Pop=>{if matches!(pop(&mut f)?,Ty::Uninit(..)|Ty::Top){return Err("flow invalid pop".into());}},
            Ins::Ret=>{need(&mut f,Ty::Int)?;if !f.stack.is_empty(){return Err("flow return stack".into());}fall=false;},
        }
        if f.stack.len()>m.max{return Err("flow max_stack".into());}
        if fall{targets.push(code.get(i+1).ok_or("flow falls off method")?.0);}
        let mut edges=targets.into_iter().map(|t|(t,f.clone())).collect::<Vec<_>>();
        if matches!(op,Ins::Math(0x6c)){if let Some(h)=m.handlers.iter().find(|h|h.start<=pc&&pc<h.end){let mut ex=before;ex.stack=vec![Ty::Ref];if m.max<1{return Err("handler stack limit".into());}edges.push((h.target,ex));}}
        for (t,f) in edges{let j=code.binary_search_by_key(&t,|x|x.0).map_err(|_|"flow target")?;
            if t<=pc&&f.locals.iter().chain(&f.stack).any(|x|matches!(x,Ty::Uninit(..))){return Err("flow uninitialized backward edge".into());}
            let f=constrain(f.clone(),m.frames.iter().find(|frame|frame.pc==t))?;
            match &mut states[j]{None=>{states[j]=Some(f.clone());queue.push_back(j);},Some(old)=>{
                if old.stack!=f.stack{return Err("flow incompatible stack join".into());}
                let mut changed=false;for (a,b) in old.locals.iter_mut().zip(&f.locals){if *a!=*b&&*a!=Ty::Top{*a=Ty::Top;changed=true;}}
                if changed{queue.push_back(j);}
            }}
        }
    }
    // A declared Top local forgets a value: it cannot be loaded afterwards.
    // Constrain the incoming abstract states during propagation (see merge below).
    for frame in &m.frames{
        let j=code.binary_search_by_key(&frame.pc,|x|x.0).map_err(|_|"stackmap target")?;
        if let Some(inferred)=&states[j]{check_frame(inferred,frame)?;}
    }
    Ok(())
}
fn compatible(actual:Ty,declared:stackmap::Type)->bool{
    match declared{stackmap::Type::Top=>true,stackmap::Type::Int=>actual==Ty::Int,stackmap::Type::Ref=>actual==Ty::Ref,stackmap::Type::Uninit(pc)=>matches!(actual,Ty::Uninit(p,_) if p==pc),stackmap::Type::UninitThis=>false}
}
fn check_frame(f:&Frame,d:&stackmap::Frame)->Result<()>{
    if f.stack.len()!=d.stack.len()||f.stack.iter().zip(&d.stack).any(|(&a,&b)|b==stackmap::Type::Top||!compatible(a,b)){return Err("stackmap operand mismatch".into());}
    for (i,&a) in f.locals.iter().enumerate(){if !compatible(a,d.locals.get(i).copied().unwrap_or(stackmap::Type::Top)){return Err("stackmap local mismatch".into());}}
    Ok(())
}
fn constrain(mut f:Frame,d:Option<&stackmap::Frame>)->Result<Frame>{
    if let Some(d)=d{check_frame(&f,d)?;for (i,t) in f.locals.iter_mut().enumerate(){if d.locals.get(i).copied().unwrap_or(stackmap::Type::Top)==stackmap::Type::Top{*t=Ty::Top;}}}Ok(f)
}

