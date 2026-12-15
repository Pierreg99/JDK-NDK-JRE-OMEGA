use omega_toolchain::{jdk, jre, ndk, MAGIC};
fn program(expr: &str) -> String {
    format!("public class Demo {{ public static int value() {{ return {expr}; }} }}")
}
#[test]
fn arithmetic() {
    for (expr, expected) in [("2+3*4",14),("(2+3)*4",20),("9-3-2",4),("-(2+3)",-5),("2147483647+1",i32::MIN),("65536*65536",0)] {
        assert_eq!(jre::run(&jdk::compile(&program(expr)).unwrap()).unwrap(), expected);
    }
}
#[test]
fn invalid_source() {
    for expr in ["", "2 / 3", "2 3", "2147483648", "(1", "1.2", "a", "1; return 2"] {
        assert!(jdk::compile(&program(expr)).is_err(), "{expr}");
    }
}
#[test]
fn source_limits() {
    assert!(jdk::compile(&program(&format!("{}1", "-".repeat(65)))).is_err());
    assert!(jdk::compile(&" ".repeat(16385)).is_err());
}
#[test]
fn malformed_bytecode() {
    for bytes in [vec![], b"OMBC\x02".to_vec(), [MAGIC.as_slice(), &[1,0]].concat(), [MAGIC.as_slice(), &[2,255]].concat(), [MAGIC.as_slice(), &[99]].concat(), [MAGIC.as_slice(), &[1,1,0,0,0,255,0]].concat()] {
        assert!(jre::run(&bytes).is_err());
        assert!(ndk::emit_x86_64(&bytes).is_err());
    }
}
#[test]
fn deterministic_native_bytes() {
    let code = jdk::compile(&program("2+3")).unwrap();
    assert_eq!(ndk::emit_x86_64(&code).unwrap(), vec![0x68,2,0,0,0,0x68,3,0,0,0,0x59,0x58,0x01,0xc8,0x50,0x58,0xc3]);
    assert_eq!(code, jdk::compile(&program("2+3")).unwrap());
}
#[test]
fn stack_budget() {
    let mut b = MAGIC.to_vec();
    for _ in 0..257 { b.extend([1,0,0,0,0]); }
    assert!(jre::verify(&b).is_err());
}
