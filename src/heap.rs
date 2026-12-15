//! Nonmoving bounded heap, integer fields only; explicit roots supplied by runtime.
use crate::Result;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Kind{Object,Owner}
struct Slot{kind:Kind,initialized:bool,fields:Vec<i32>}
pub struct Heap{slots:Vec<Option<Slot>>}
impl Heap{
    pub fn new()->Self{Self{slots:Vec::new()}}
    pub fn live(&self)->usize{self.slots.iter().filter(|s|s.is_some()).count()}
    pub fn allocate(&mut self,kind:Kind,n:usize)->Result<usize>{
        if n>64||kind==Kind::Object&&n!=0{return Err("invalid layout".into());}
        let slot=Some(Slot{kind,initialized:false,fields:vec![0;n]});
        if let Some(i)=self.slots.iter().position(|s|s.is_none()){self.slots[i]=slot;return Ok(i);}
        if self.slots.len()>=1024{return Err("allocation limit".into());}let i=self.slots.len();self.slots.push(slot);Ok(i)
    }
    fn slot(&self,i:usize)->Result<&Slot>{self.slots.get(i).and_then(Option::as_ref).ok_or_else(||"invalid object handle".into())}
    fn slot_mut(&mut self,i:usize)->Result<&mut Slot>{self.slots.get_mut(i).and_then(Option::as_mut).ok_or_else(||"invalid object handle".into())}
    pub fn initialized(&self,i:usize)->bool{self.slot(i).map(|s|s.initialized).unwrap_or(false)}
    pub fn init(&mut self,i:usize,kind:Kind)->Result<()>{let s=self.slot_mut(i)?;if s.kind!=kind||s.initialized{return Err("invalid constructor receiver".into());}s.initialized=true;Ok(())}
    pub fn get(&self,i:usize,f:usize)->Result<i32>{let s=self.slot(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}s.fields.get(f).copied().ok_or_else(||"field bounds".into())}
    pub fn put(&mut self,i:usize,f:usize,n:i32)->Result<()>{let s=self.slot_mut(i)?;if !s.initialized||s.kind!=Kind::Owner{return Err("invalid field receiver".into());}*s.fields.get_mut(f).ok_or("field bounds")?=n;Ok(())}
    pub fn collect(&mut self,roots:&[usize])->usize{let mut marked=vec![false;self.slots.len()];for &i in roots{if let Some(v)=marked.get_mut(i){*v=true;}}let mut count=0;for (i,s) in self.slots.iter_mut().enumerate(){if !marked[i]&&s.take().is_some(){count+=1;}}count}
}
