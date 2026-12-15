//! Original experimental Java-subset toolchain, not Java SE compatible.
pub mod jdk;
pub mod jre;
pub mod ndk;
pub const MAGIC: &[u8; 5] = b"OMBC\x01";
pub const MAX_CODE: usize = 32768;
pub type Result<T> = std::result::Result<T, String>;

pub mod classfile;
pub mod elf;
pub mod cfront;

pub mod heap;
pub mod c_runtime;

pub mod android;
