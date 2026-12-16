//! Nonmoving bounded heap, typed integer and reference fields; explicit roots supplied by runtime.
use crate::Result;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Kind{Object,Owner}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FieldKind{Int,Ref}
#[derive(Clone,Copy,Debug)]enum Field{Int(i32),Ref(Option<usize>)}
struct Slot{kind:Kind,initialized:bool,fields:Vec<Field>}
pub struct Heap{slots:Vec<Option<Slot>>}
impl Heap{
    pub fn new()->Self{Self{slots:Vec::new()}}
    pub fn live(&self)->usize{self.slots.iter().filter(|s|s.is_some()).count()}
    pub fn allocate(&mut self,kind:Kind,n:usize)->Result<usize>{
        if n>64{return Err("invalid layout".into());} self.allocate_typed(kind,&vec![FieldKind::Int;n])
    }
    pub fn allocate_typed(&mut self,kind:Kind,layout:&[FieldKind])->Result<usize>{
        let n=layout.len();if n>64||kind==Kind::Object&&n!=0{return Err("invalid layout".into());}
        let slot=Some(Slot{kind,initialized:false,fields:layout.iter().map(|t|match t{FieldKind::Int=>Field::Int(0),FieldKind::Ref=>Field::Ref(None)}).collect()});
        if let Some(i)=self.slots.iter().position(|s|s.is_none()){self.slots[i]=slot;return Ok(i);}
        if self.slots.len()>=1024{return Err("allocation limit".into());}let i=self.slots.len();self.slots.push(slot);Ok(i)
    }
    fn slot(&self,i:usize)->Result<&Slot>{self.slots.get(i).and_then(Option::as_ref).ok_or_else(||"invalid object handle".into())}
    fn slot_mut(&mut self,i:usize)->Result<&mut Slot>{self.slots.get_mut(i).and_then(Option::as_mut).ok_or_else(||"invalid object handle".into())}
    pub fn is_owner(&self,i:usize)->bool{self.slot(i).map(|s|s.initialized&&s.kind==Kind::Owner).unwrap_or(false)}
    pub fn initialized(&self,i:usize)->bool{self.slot(i).map(|s|s.initialized).unwrap_or(false)}
    pub fn init(&mut self,i:usize,kind:Kind)->Result<()>{let s=self.slot_mut(i)?;if s.kind!=kind||s.initialized{return Err("invalid constructor receiver".into());}s.initialized=true;Ok(())}
    pub fn get(&self,i:usize,f:usize)->Result<i32>{let s=self.slot(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}match s.fields.get(f){Some(Field::Int(n))=>Ok(*n),_=>Err("integer field mismatch".into())}}
    pub fn put(&mut self,i:usize,f:usize,n:i32)->Result<()>{let s=self.slot_mut(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}match s.fields.get_mut(f){Some(Field::Int(x))=>{*x=n;Ok(())},_=>Err("integer field mismatch".into())}}
    pub fn get_ref(&self,i:usize,f:usize)->Result<Option<usize>>{let s=self.slot(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}match s.fields.get(f){Some(Field::Ref(v))=>Ok(*v),_=>Err("reference field mismatch".into())}}
    pub fn put_ref(&mut self,i:usize,f:usize,v:Option<usize>)->Result<()>{if let Some(h)=v{if !self.initialized(h){return Err("invalid referenced object".into());}}let s=self.slot_mut(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}match s.fields.get_mut(f){Some(Field::Ref(x))=>{*x=v;Ok(())},_=>Err("reference field mismatch".into())}}
    pub fn collect(&mut self,roots:&[usize])->usize{let mut marked=vec![false;self.slots.len()];let mut work=roots.to_vec();while let Some(i)=work.pop(){if i>=marked.len()||marked[i]{continue;}marked[i]=true;if let Some(s)=&self.slots[i]{for f in &s.fields{if let Field::Ref(Some(j))=f{work.push(*j);}}}}let mut count=0;for (i,s) in self.slots.iter_mut().enumerate(){if !marked[i]&&s.take().is_some(){count+=1;}}count}
}
