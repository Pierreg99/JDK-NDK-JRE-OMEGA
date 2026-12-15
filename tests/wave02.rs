use omega_toolchain::{classfile,cfront,elf,jdk,jre};
fn ombc(expr:&str)->Vec<u8>{jdk::compile(&format!("public class Demo {{ public static int value() {{ return {expr}; }} }}")).unwrap()}
#[test] fn class_round_trip(){
    for s in ["2+3*4","-(32768+500000)","2147483647+1","65536*65536","1-2-3"] {
        let o=ombc(s); let c=classfile::emit("Demo",&o).unwrap();
        assert_eq!(&c[..4],&[0xca,0xfe,0xba,0xbe]);
        assert_eq!(classfile::parse_value(&c).unwrap(),o);
    }
}
#[test] fn class_truncations(){
    let c=classfile::emit("Demo",&ombc("100000+7")).unwrap();
    for i in 0..c.len(){assert!(classfile::parse_value(&c[..i]).is_err(),"prefix {i}");}
    let mut bad=c.clone();bad.push(0);assert!(classfile::parse_value(&bad).is_err());
    let mut bad=c;bad[10]=99;assert!(classfile::parse_value(&bad).is_err());
}
#[test] fn class_limits(){
    assert!(classfile::parse_value(&vec![0;262145]).is_err());
    assert!(classfile::emit("Bad/Name",&ombc("1")).is_err());
}
#[test] fn c_frontend(){
    let o=cfront::compile("int omega_value(void) { return (2+5)*6; }").unwrap();
    assert_eq!(jre::run(&o).unwrap(),42);
    for x in ["int omega_value(void){return 01;}","int omega_value(void){return 1--2;}","int omega_value(void){return 2147483647+1;}","int x(void){return 1;}","int omega_value(void){return 1/2;}"]{
        assert!(cfront::compile(x).is_err(),"{x}");
    }
}
#[test] fn elf_layout(){
    let o=elf::emit(&ombc("42")).unwrap();assert_eq!(&o[..7],b"\x7fELF\x02\x01\x01");
    let sh=u64::from_le_bytes(o[40..48].try_into().unwrap()) as usize;
    assert_eq!(o.len(),sh+6*64);assert_eq!(&o[16..20],&[1,0,62,0]);
    assert!(o.windows(12).any(|w|w==b"omega_value\0"));
    assert!(elf::emit(b"bad").is_err());
}
