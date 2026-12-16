use omega_toolchain::{jdk, jre, ndk, classfile, elf, cfront, c_runtime, android, Result};
use std::{env, fs, io::{Read, Write}, path::Path};
fn read_bounded(path: &str, limit: usize) -> Result<Vec<u8>> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() > limit { return Err("input size limit".into()); }
    Ok(data)
}
fn write_new(path: &str, data: &[u8]) -> Result<()> {
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(Path::new(path)).map_err(|e| e.to_string())?;
    file.write_all(data).map_err(|e| e.to_string())
}
fn command(args: &[String]) -> Result<()> {
    match args {
        [cmd, input, output] if cmd == "compile" => {
            let bytes = read_bounded(input, 16384)?;
            let source = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
            write_new(output, &jdk::compile(source)?)
        }
        [cmd, input] if cmd == "run" => {
            println!("{}", jre::run(&read_bounded(input, omega_toolchain::MAX_CODE)?)?); Ok(())
        }
        [cmd, input, output] if cmd == "native-x86_64" => {
            write_new(output, &ndk::emit_x86_64(&read_bounded(input, omega_toolchain::MAX_CODE)?)?)
        }
        [cmd, input, name, output] if cmd == "class-emit" => {
            write_new(output, &classfile::emit(name, &read_bounded(input, omega_toolchain::MAX_CODE)?)?)
        }
        [cmd, input, output] if cmd == "class-import" => {
            write_new(output, &classfile::parse_value(&read_bounded(input,262144)?)?)
        }
        [cmd, input, output] if cmd == "elf-x86_64" => {
            write_new(output,&elf::emit(&read_bounded(input,omega_toolchain::MAX_CODE)?)?)
        }
        [cmd, input, output] if cmd == "c-compile" => {
            let bytes=read_bounded(input,16384)?;
            write_new(output,&cfront::compile(std::str::from_utf8(&bytes).map_err(|e|e.to_string())?)?)
        }
        [cmd,input] if cmd=="class-run"=>{
            println!("{}",classfile::execute(&read_bounded(input,262144)?)?);Ok(())
        }
        [cmd,output] if cmd=="elf-entry"=>write_new(output,&elf::entry_object()),
        [cmd,entry,value,output] if cmd=="elf-link"=>{
            write_new(output,&elf::link(&read_bounded(entry,262144)?,&read_bounded(value,262144)?)?)
        }
        [cmd,input,arg] if cmd=="c-run"=>{
            let src=read_bounded(input,16384)?;let p=c_runtime::compile(std::str::from_utf8(&src).map_err(|e|e.to_string())?)?;
            println!("{}",p.run(arg.parse().map_err(|_|"invalid int input")?)?);Ok(())
        }
        [cmd,input,output] if cmd=="native-aarch64"=>write_new(output,&ndk::emit_aarch64(&read_bounded(input,omega_toolchain::MAX_CODE)?)?),
        [cmd,output,inputs @ ..] if cmd=="elf-link-many"=>{
            if !(2..=16).contains(&inputs.len()){return Err("object count limit".into());}
            let objects=inputs.iter().map(|p|read_bounded(p,262144)).collect::<Result<Vec<_>>>()?;write_new(output,&elf::link_many(&objects)?)
        }
        [cmd,input,output] if cmd=="c-native-x86_64"=>{
            let src=read_bounded(input,16384)?;let p=c_runtime::compile(std::str::from_utf8(&src).map_err(|e|e.to_string())?)?;
            write_new(output,&elf::emit_c_native(&p)?)
        }
        [cmd,name,api] if cmd=="android-target"=>{println!("{}",android::target(name,api.parse().map_err(|_|"invalid API")?)?);Ok(())}
        [cmd,input] if cmd=="class-verify"=>{classfile::verify_extended(&read_bounded(input,262144)?)?;println!("verified restricted class");Ok(())}
        [cmd,abi,input,output] if cmd=="android-object"||cmd=="jni-object"=>write_new(output,&elf::emit_android(&read_bounded(input,omega_toolchain::MAX_CODE)?,abi,cmd=="jni-object")?),
        [cmd,input,output] if cmd=="c-native-aarch64"||cmd=="c-raw-aarch64"=>{
            let src=read_bounded(input,16384)?;let p=c_runtime::compile(std::str::from_utf8(&src).map_err(|e|e.to_string())?)?;
            let b=if cmd=="c-native-aarch64"{elf::emit_c_arm64(&p)?}else{p.emit_aarch64()?};write_new(output,&b)
        }
        _ => Err("usage: omega-toolchain compile <source> <new.obc> | run <file.obc> | native-x86_64 <file.obc> <new.bin> | class-emit <file.obc> <ClassName> <new.class> | class-import <file.class> <new.obc> | elf-x86_64 <file.obc> <new.o> | c-compile <file.c> <new.obc> | class-run <file.class> | elf-entry <new.o> | elf-link <entry.o> <value.o> <new.elf> | c-run <file.c> <int> | native-aarch64 <file.obc> <new.bin> | elf-link-many <new.elf> <objects...> | c-native-x86_64 <file.c> <new.o> | android-target <abi> <api> | class-verify <file.class> | android-object <abi> <file.obc> <new.o> | jni-object <abi> <file.obc> <new.o> | c-native-aarch64 <file.c> <new.o> | c-raw-aarch64 <file.c> <new.bin>".into()),
    }
}
fn main() {
    if let Err(e) = command(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("omega: {e}"); std::process::exit(1);
    }
}
