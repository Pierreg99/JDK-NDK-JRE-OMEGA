//! Android ABI contract inventory. Does not provide a sysroot or Android binaries.
use crate::Result;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Abi{pub name:&'static str,pub triple:&'static str,pub machine:u16,pub elf_class:u8,pub min_api:u32}
pub const ABIS:[Abi;4]=[
Abi{name:"arm64-v8a",triple:"aarch64-linux-android",machine:183,elf_class:2,min_api:21},
Abi{name:"armeabi-v7a",triple:"armv7a-linux-androideabi",machine:40,elf_class:1,min_api:21},
Abi{name:"x86",triple:"i686-linux-android",machine:3,elf_class:1,min_api:21},
Abi{name:"x86_64",triple:"x86_64-linux-android",machine:62,elf_class:2,min_api:21}];
pub fn target(name:&str,api:u32)->Result<String>{let a=ABIS.iter().find(|a|a.name==name).ok_or("unknown Android ABI")?;if !(a.min_api..=100).contains(&api){return Err("API outside OMEGA policy range".into());}Ok(format!("{}{}",a.triple,api))}
pub fn inspect_shared_header(name:&str,b:&[u8])->Result<()>{let a=ABIS.iter().find(|a|a.name==name).ok_or("unknown Android ABI")?;let n=if a.elf_class==2{64}else{52};if b.len()<n||&b[..4]!=b"\x7fELF"||b[4]!=a.elf_class||b[5]!=1||b[6]!=1||u16::from_le_bytes([b[16],b[17]])!=3||u16::from_le_bytes([b[18],b[19]])!=a.machine||u32::from_le_bytes(b[20..24].try_into().unwrap())!=1{return Err("ELF ABI header mismatch".into());}Ok(())}
