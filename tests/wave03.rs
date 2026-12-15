use omega_toolchain::{classfile,cfront,elf,jdk,jre};
#[test] fn c_local_values(){
    let b=cfront::compile("int omega_value(void){int a=6;int b=a+1;a=b*6;return a;}").unwrap();
    assert_eq!(jre::run(&b).unwrap(),42);
    for s in ["int omega_value(void){int a=a;return a;}","int omega_value(void){int a=2147483647;a=a+1;return a;}","int omega_value(void){int a=1;int a=2;return a;}","int omega_value(void){a=1;return a;}"]{assert!(cfront::compile(s).is_err(),"{s}");}
}
#[test] fn extended_basic_and_truncation(){
    let b=jdk::compile("public class Demo { public static int value() { return 7*6; } }").unwrap();
    let c=classfile::emit("Demo",&b).unwrap();assert_eq!(classfile::execute(&c).unwrap(),42);
    for i in 0..c.len(){assert!(classfile::execute(&c[..i]).is_err());}
}
#[test] fn linker_structure(){
    let b=jdk::compile("public class Demo { public static int value() { return 42; } }").unwrap();
    let e=elf::entry_object();let v=elf::emit(&b).unwrap();let x=elf::link(&e,&v).unwrap();
    assert_eq!(&x[16..20],&[2,0,62,0]);assert_eq!(&x[4096..4101],&[0xe8,11,0,0,0]);
    let mut bad=e.clone();bad[64]^=1;assert!(elf::link(&bad,&v).is_err());
    for i in 0..v.len(){assert!(elf::link(&e,&v[..i]).is_err());}
}
