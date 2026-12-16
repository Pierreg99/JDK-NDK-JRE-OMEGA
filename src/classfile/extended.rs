//! Bounded direct execution of selected JVM instructions, not a JVM verifier.
use super::*;
#[path = "stackmap.rs"] mod stackmap;
use crate::heap::{Heap,Kind,FieldKind};
#[path = "flow.rs"] mod flow;
#[derive(Clone, Copy, Debug)]
enum Ins { Push(i32), Load(usize), Store(usize), Inc(usize,i32), Math(u8), Neg, Jump(usize), If(u8,usize), Call(usize), Ret, New(bool), Dup, Init(bool), Get(usize), Put(usize), GetRef(usize), PutRef(usize), ALoad(usize), AStore(usize), Null, IfNull(bool,usize), Pop }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Val { Int(i32), Ref(usize), Null }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum Arg{Int,Object,Owner}
#[derive(Clone,Copy)] struct Handler{start:usize,end:usize,target:usize}
struct Method { name:String, desc:String, args:Vec<Arg>, max:usize, locals:usize, code:Vec<u8>, frames:Vec<stackmap::Frame>, handlers:Vec<Handler> }
struct Program { methods:Vec<Method>, ins:Vec<Vec<(usize,Ins)>>, entry:usize, fields:Vec<FieldKind> }
fn args(desc:&str,owner:&str)->Result<Vec<Arg>>{
    let mut s=desc.strip_prefix('(').and_then(|s|s.strip_suffix(")I")).ok_or("only int return supported")?;
    let mut a=Vec::new();while !s.is_empty(){if a.len()>=8{return Err("argument limit".into());}
        if let Some(t)=s.strip_prefix('I'){a.push(Arg::Int);s=t;}
        else if let Some(t)=s.strip_prefix('L'){let (name,rest)=t.split_once(';').ok_or("bad descriptor")?;
            a.push(if name=="java/lang/Object"{Arg::Object}else if name==owner{Arg::Owner}else{return Err("unsupported reference argument".into());});s=rest;}
        else{return Err("unsupported method descriptor".into());}
    }Ok(a)
}
fn method_ref<'a>(cp:&'a [Cp],i:u16)->Result<(&'a str,&'a str,&'a str)>{
    if let Cp::Method(c,p)=entry(cp,i)? {
        if let Cp::Pair(n,d)=entry(cp,*p)? {return Ok((class(cp,*c)?,utf(cp,*n)?,utf(cp,*d)?));}
    }
    Err("invalid method reference".into())
}
fn decode(m:&Method, cp:&[Cp], owner:&str, methods:&[Method], fields:&[(String,FieldKind)], own_ctor:bool)->Result<Vec<(usize,Ins)>>{
    let mut r=Reader::new(&m.code); let mut out=Vec::new();
    while !r.done(){
        let pc=r.pos; let tag=r.u1()?;
        let target=|r:&mut Reader<'_>|->Result<usize>{
            let v=pc as i64+r.u2()? as i16 as i64;
            if v<0 || v>=m.code.len() as i64 {return Err("branch out of bounds".into());} Ok(v as usize)
        };
        let op=match tag {
            0x01=>Ins::Null,
            0x02..=0x08=>Ins::Push(tag as i32-3),
            0x10=>Ins::Push(r.u1()? as i8 as i32),
            0x11=>Ins::Push(r.u2()? as i16 as i32),
            0x12=>Ins::Push(integer(cp,r.u1()? as u16)?),
            0x13=>Ins::Push(integer(cp,r.u2()?)?),
            0x15=>Ins::Load(r.u1()? as usize),0x1a..=0x1d=>Ins::Load((tag-0x1a) as usize),
            0x19=>Ins::ALoad(r.u1()? as usize),0x2a..=0x2d=>Ins::ALoad((tag-0x2a) as usize),
            0x36=>Ins::Store(r.u1()? as usize),0x3b..=0x3e=>Ins::Store((tag-0x3b) as usize),
            0x3a=>Ins::AStore(r.u1()? as usize),0x4b..=0x4e=>Ins::AStore((tag-0x4b) as usize),
            0x57=>Ins::Pop,0x59=>Ins::Dup,
            0x60|0x64|0x68|0x6c=>Ins::Math(tag),0x74=>Ins::Neg,
            0x84=>Ins::Inc(r.u1()? as usize,r.u1()? as i8 as i32),
            0x99..=0xa4=>Ins::If(tag,target(&mut r)?),0xa7=>Ins::Jump(target(&mut r)?),
            0xc6|0xc7=>Ins::IfNull(tag==0xc6,target(&mut r)?),
            0xac=>Ins::Ret,
            0xb8=>{
                let (c,n,d)=method_ref(cp,r.u2()?)?;
                if c!=owner {return Err("external static call unsupported".into());}
                Ins::Call(methods.iter().position(|m|m.name==n && m.desc==d).ok_or("missing static method")?)
            }
            0xbb=>{let c=class(cp,r.u2()?)?;if c=="java/lang/Object"{Ins::New(false)}else if c==owner&&own_ctor{Ins::New(true)}else{return Err("unsupported allocation class".into());}}
            0xb7=>{let (c,n,d)=method_ref(cp,r.u2()?)?;if n!="<init>"||d!="()V"{return Err("unsupported constructor".into());}if c=="java/lang/Object"{Ins::Init(false)}else if c==owner&&own_ctor{Ins::Init(true)}else{return Err("unsupported constructor".into());}}
            0xb4|0xb5=>{
                let idx=r.u2()?;let (c,p)=match entry(cp,idx)?{Cp::Field(c,p)=>(*c,*p),_=>return Err("not a field reference".into())};
                let (n,d)=match entry(cp,p)?{Cp::Pair(n,d)=>(utf(cp,*n)?,utf(cp,*d)?),_=>return Err("bad field pair".into())};
                if class(cp,c)?!=owner{return Err("unsupported field owner".into());}
                let kind=if d=="I"{FieldKind::Int}else if d=="Ljava/lang/Object;"{FieldKind::Ref}else{return Err("unsupported field type".into());};
                let i=fields.iter().position(|f|f.0==n&&f.1==kind).ok_or("unknown field")?;
                match (tag,kind){(0xb4,FieldKind::Int)=>Ins::Get(i),(0xb5,FieldKind::Int)=>Ins::Put(i),(0xb4,FieldKind::Ref)=>Ins::GetRef(i),_=>Ins::PutRef(i)}
            }
            _=>return Err(format!("unsupported extended JVM opcode {tag:#x}")),
        };
        match op {
            Ins::Load(i)|Ins::Store(i)|Ins::ALoad(i)|Ins::AStore(i)|Ins::Inc(i,_) if i>=m.locals=>return Err("local index out of bounds".into()),
            _=>{}
        }
        out.push((pc,op));
    }
    for (_,op) in &out {
        if let Ins::Jump(t)|Ins::If(_,t)|Ins::IfNull(_,t)=*op {
            if out.binary_search_by_key(&t,|x|x.0).is_err(){return Err("branch into instruction operand".into());}
        }
    }
    for h in &m.handlers{
        if h.start>=h.end || h.end>m.code.len() || [h.start,h.target].iter().any(|t|out.binary_search_by_key(t,|x|x.0).is_err()) ||
            (h.end!=m.code.len()&&out.binary_search_by_key(&h.end,|x|x.0).is_err()){return Err("invalid exception range".into());}
    }
    for t in &m.frames {if out.binary_search_by_key(&t.pc,|x|x.0).is_err(){return Err("stackmap frame inside instruction".into());}}
    Ok(out)
}
fn parse(data:&[u8])->Result<Program>{
    if data.len()>LIMIT{return Err("classfile size limit".into());}
    let mut r=Reader::new(data);
    if r.u4()?!=0xcafebabe || r.u2()?!=0 || !(49..=65).contains(&r.u2()?){return Err("unsupported class header".into());}
    let cp=pool(&mut r)?;
    let flags=r.u2()?; if flags&!0x0031!=0 || flags&1==0{return Err("unsupported class flags".into());}
    let owner=class(&cp,r.u2()?)?;
    if class(&cp,r.u2()?)?!="java/lang/Object" || r.u2()?!=0{return Err("unsupported superclass/interfaces".into());}
    let field_count=r.u2()?;if field_count>64{return Err("field limit".into());}
    let mut fields=Vec::<(String,FieldKind)>::new();
    for _ in 0..field_count {let flags=r.u2()?;let n=utf(&cp,r.u2()?)?;let d=utf(&cp,r.u2()?)?;
        if ![0,1,2,4].contains(&flags)||fields.iter().any(|f|f.0==n){return Err("unsupported instance field".into());}
        let kind=match d{"I"=>FieldKind::Int,"Ljava/lang/Object;"=>FieldKind::Ref,_=>return Err("unsupported field type".into())};
        if r.u2()?!=0{return Err("field attributes unsupported".into());}fields.push((n.into(),kind));
    }
    let count=r.u2()?; if !(1..=64).contains(&count){return Err("method limit".into());}
    let mut methods:Vec<Method>=Vec::new(); let mut ctor=false;
    for _ in 0..count {
        let flags=r.u2()?;let name=utf(&cp,r.u2()?)?;let desc=utf(&cp,r.u2()?)?;
        let is_ctor=name=="<init>";
        let argc=if is_ctor {if ctor||flags!=1||desc!="()V"{return Err("unsupported constructor".into());}ctor=true;Vec::new()}
            else {if flags!=9 && flags!=10 && flags!=8 && flags!=12{return Err("unsupported static flags".into());}args(desc,owner)?};
        if methods.iter().any(|m|m.name==name&&m.desc==desc){return Err("duplicate method".into());}
        let mut found=false;
        for _ in 0..r.u2()? {
            let attr=utf(&cp,r.u2()?)?;let n=r.u4()? as usize;let bytes=r.take(n)?;
            if attr!="Code"{continue;} if found{return Err("duplicate Code".into());}found=true;
            let mut c=Reader::new(bytes);let max=c.u2()? as usize;let locals=c.u2()? as usize;let len=c.u4()? as usize;
            if max>256||locals>256||locals<argc.len()||len==0||len>8192{return Err("frame/code limit".into());}
            let code=c.take(len)?;
            let count=c.u2()?;if count>32||is_ctor&&count!=0{return Err("handler limit".into());}
            let mut handlers=Vec::new();for _ in 0..count{let start=c.u2()? as usize;let end=c.u2()? as usize;let target=c.u2()? as usize;let catch=c.u2()?;
                if catch==0||class(&cp,catch)?!="java/lang/ArithmeticException"{return Err("only ArithmeticException handlers supported".into());}
                handlers.push(Handler{start,end,target});
            }
            let mut frames=Vec::new();let mut seen=false;
            for _ in 0..c.u2()? {let n=utf(&cp,c.u2()?)?;let len=c.u4()? as usize;let data=c.take(len)?;
                if n=="StackMapTable"{if seen{return Err("duplicate StackMapTable".into());}seen=true;frames=stackmap::check(data,&cp,code,&argc,locals,max,is_ctor)?;}
            }
            if !c.done(){return Err("trailing Code bytes".into());}
            if is_ctor {
                if max!=1||locals!=1||len!=5||code[0]!=0x2a||code[1]!=0xb7||code[4]!=0xb1||
                    method_ref(&cp,u16::from_be_bytes([code[2],code[3]]))?!=("java/lang/Object","<init>","()V"){return Err("unsupported constructor body".into());}
            } else {methods.push(Method{name:name.into(),desc:desc.into(),args:argc,max,locals,code:code.to_vec(),frames,handlers});}
        }
        if !found{return Err("missing Code".into());}
    }
    attrs(&mut r,&cp)?;if !r.done(){return Err("trailing class bytes".into());}
    let entry=methods.iter().position(|m|m.name=="value"&&m.desc=="()I").ok_or("missing value()I")?;
    let ins=methods.iter().map(|m|decode(m,&cp,owner,&methods,&fields,ctor)).collect::<Result<Vec<_>>>()?;
    for (m,code) in methods.iter().zip(&ins){flow::check(m,code,&methods)?;}
    Ok(Program{methods,ins,entry,fields:fields.into_iter().map(|f|f.1).collect()})
}
fn pop(s:&mut Vec<Val>)->Result<Val>{s.pop().ok_or_else(||"stack underflow".into())}
fn int(v:Val)->Result<i32>{if let Val::Int(n)=v{Ok(n)}else{Err("expected int".into())}}
fn reference(v:Val,heap:&Heap)->Result<Val>{
    match v {Val::Null=>Ok(v),Val::Ref(i) if heap.initialized(i)=>Ok(v),_=>Err("expected initialized reference".into())}
}
fn compare(tag:u8,a:i32,b:i32)->bool{match tag{0=>a==b,1=>a!=b,2=>a<b,3=>a>=b,4=>a>b,5=>a<=b,_=>false}}
fn run(p:&Program,index:usize,argv:Vec<Val>,fuel:&mut u32,heap:&mut Heap,depth:usize,callers:&mut Vec<Vec<usize>>)->Result<i32>{
    if depth>=32{return Err("call depth limit".into());}
    let m=&p.methods[index];let ins=&p.ins[index];
    if argv.len()!=m.args.len(){return Err("argument count".into());}
    let mut locals=vec![None;m.locals];for (i,n) in argv.into_iter().enumerate(){locals[i]=Some(n);}
    let mut s=Vec::new();let mut ip=0usize;
    loop {
        *fuel=fuel.checked_sub(1).ok_or("instruction budget exceeded")?;
        let (pc,op)=*ins.get(ip).ok_or("fell off method")?;ip+=1;
        let mut jump=None;
        match op {
            Ins::Push(n)=>s.push(Val::Int(n)),Ins::Null=>s.push(Val::Null),
            Ins::Load(i)=>s.push(Val::Int(int(locals[i].ok_or("uninitialized local")?)?)),
            Ins::Store(i)=>locals[i]=Some(Val::Int(int(pop(&mut s)?)?)),
            Ins::ALoad(i)=>s.push(reference(locals[i].ok_or("uninitialized local")?,heap)?),
            Ins::AStore(i)=>locals[i]=Some(reference(pop(&mut s)?,heap)?),
            Ins::Inc(i,n)=>locals[i]=Some(Val::Int(int(locals[i].ok_or("uninitialized local")?)?.wrapping_add(n))),
            Ins::Math(tag)=>{let b=int(pop(&mut s)?)?;let a=int(pop(&mut s)?)?;
                if tag==0x6c&&b==0{
                    let h=m.handlers.iter().find(|h|h.start<=pc&&pc<h.end).ok_or("uncaught ArithmeticException")?;
                    s.clear();let mut live=roots(&locals,&s);live.extend(callers.iter().flatten().copied());if heap.live()>=768{heap.collect(&live);}
                    let id=heap.allocate(Kind::Object,0)?;heap.init(id,Kind::Object)?;s.push(Val::Ref(id));jump=Some(h.target);
                }else{s.push(Val::Int(match tag{0x60=>a.wrapping_add(b),0x64=>a.wrapping_sub(b),0x6c=>a.wrapping_div(b),_=>a.wrapping_mul(b)}));}
            }
            Ins::Neg=>{let n=int(pop(&mut s)?)?;s.push(Val::Int(n.wrapping_neg()));}
            Ins::Jump(t)=>jump=Some(t),
            Ins::If(tag,t)=>{let b=int(pop(&mut s)?)?;let yes=if tag<=0x9e{compare(tag-0x99,b,0)}else{compare(tag-0x9f,int(pop(&mut s)?)?,b)};if yes{jump=Some(t);}}
            Ins::IfNull(is_null,t)=>{let v=reference(pop(&mut s)?,heap)?;if (v==Val::Null)==is_null{jump=Some(t);}}
            Ins::Call(i)=>{let mut a=Vec::new();for arg in p.methods[i].args.iter().rev(){let v=pop(&mut s)?;match arg{Arg::Int=>{int(v)?;},Arg::Object=>{reference(v,heap)?;},Arg::Owner=>{reference(v,heap)?;if let Val::Ref(h)=v{if !heap.is_owner(h){return Err("reference argument not assignable".into());}}}}a.push(v);}a.reverse();callers.push(roots(&locals,&s));let result=run(p,i,a,fuel,heap,depth+1,callers);callers.pop();s.push(Val::Int(result?));}
            Ins::New(own)=>{
                // All suspended frames contribute roots, including uninitialized handles.
                if heap.live()>=768 {
                    let mut live=roots(&locals,&s);live.extend(callers.iter().flatten().copied());heap.collect(&live);
                }
                let id=heap.allocate_typed(if own{Kind::Owner}else{Kind::Object},if own{&p.fields}else{&[]})?;s.push(Val::Ref(id));
            }
            Ins::Dup=>s.push(*s.last().ok_or("stack underflow")?),
            Ins::Init(own)=>{if let Val::Ref(i)=pop(&mut s)?{heap.init(i,if own{Kind::Owner}else{Kind::Object})?;}else{return Err("constructor requires object".into());}}
            Ins::Get(f)=>{if let Val::Ref(i)=pop(&mut s)?{s.push(Val::Int(heap.get(i,f)?));}else{return Err("null or invalid field receiver".into());}}
            Ins::Put(f)=>{let n=int(pop(&mut s)?)?;if let Val::Ref(i)=pop(&mut s)?{heap.put(i,f,n)?;}else{return Err("null or invalid field receiver".into());}}
            Ins::GetRef(f)=>{if let Val::Ref(i)=pop(&mut s)?{s.push(heap.get_ref(i,f)?.map(Val::Ref).unwrap_or(Val::Null));}else{return Err("null or invalid field receiver".into());}}
            Ins::PutRef(f)=>{let v=reference(pop(&mut s)?,heap)?;let v=match v{Val::Ref(i)=>Some(i),Val::Null=>None,_=>return Err("invalid reference".into())};if let Val::Ref(i)=pop(&mut s)?{heap.put_ref(i,f,v)?;}else{return Err("null or invalid field receiver".into());}}
            Ins::Pop=>{let v=pop(&mut s)?;if let Val::Ref(_)=v{reference(v,heap)?;}}
            Ins::Ret=>{let n=int(pop(&mut s)?)?;if !s.is_empty(){return Err("nonempty return stack".into());}return Ok(n);}
        }
        if s.len()>m.max{return Err("max_stack exceeded".into());}
        if let Some(t)=jump{ip=ins.binary_search_by_key(&t,|x|x.0).map_err(|_|"invalid jump")?;}
    }
}
fn roots(locals:&[Option<Val>],stack:&[Val])->Vec<usize>{locals.iter().flatten().chain(stack.iter()).filter_map(|v|if let Val::Ref(i)=v{Some(*i)}else{None}).collect()}
pub fn verify_extended(data:&[u8])->Result<()>{parse(data).map(|_|())}
pub fn execute(data:&[u8])->Result<i32>{
    let p=parse(data)?;let mut fuel=100_000;let mut heap=Heap::new();run(&p,p.entry,Vec::new(),&mut fuel,&mut heap,0,&mut Vec::new())
}
