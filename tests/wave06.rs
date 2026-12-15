use omega_toolchain::{classfile,elf,jdk};
fn obc()->Vec<u8>{jdk::compile("public class Demo { public static int value() { return 42; } }").unwrap()}
#[test]fn verifier_mutations(){
    let c=classfile::emit("Demo",&obc()).unwrap();assert!(classfile::verify_extended(&c).is_ok());
    let pos=c.windows(3).position(|w|w==[0x10,42,0xac]).unwrap();
    let mut bad=c.clone();bad[pos+2]=0x57;assert!(classfile::verify_extended(&bad).is_err());
    let mut bad=c.clone();bad[pos..pos+3].copy_from_slice(&[0x01,0x00,0xac]);assert!(classfile::verify_extended(&bad).is_err());
    let mut bad=c.clone();bad[pos..pos+3].copy_from_slice(&[0xa7,0,1]);assert!(classfile::verify_extended(&bad).is_err());
    for i in 0..c.len(){assert!(classfile::verify_extended(&c[..i]).is_err());}
}
#[test]fn android_objects(){for (abi,machine) in [("arm64-v8a",183u16),("x86_64",62)]{
    let b=elf::emit_android(&obc(),abi,true).unwrap();assert_eq!(&b[..7],b"\x7fELF\x02\x01\x01");
    assert_eq!(u16::from_le_bytes([b[18],b[19]]),machine);
    let symbol=b"Java_omega_Probe_value\0";assert!(b.windows(symbol.len()).any(|s|s==symbol));
    assert_eq!(u16::from_le_bytes([b[16],b[17]]),1);
}assert!(elf::emit_android(&obc(),"x86",false).is_err());}
