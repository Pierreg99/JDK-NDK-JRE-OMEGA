import pathlib,subprocess,tempfile,sys
def cmd(*args,cwd):return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def main():
    omega=pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Refs.java").write_text("public class Refs { Object next; public static int value(){Refs a=new Refs();Refs b=new Refs();a.next=b;b.next=a;b=null;for(int i=0;i<1500;i++){Object o=new Object();}if(a.next==null)return 0;return 42;} }")
        (d/"Probe.java").write_text("public class Probe { public static void main(String[] args){System.out.println(Refs.value());} }")
        cmd("javac","--release","8","Refs.java","Probe.java",cwd=d)
        assert cmd(omega,"class-run","Refs.class",cwd=d)==cmd("java","Probe",cwd=d)=="42"
        print("PASS reference fields / tracing GC / dataflow",flush=True)
        (d/"input.c").write_text("int omega_value(int input){int v_x=input*2;v_x=v_x+2;return v_x;}")
        (d/"probe.c").write_text('#include <stdlib.h>\n#include <stdio.h>\nextern int omega_value(int);\nint main(int argc,char**argv){if(argc!=2)return 1;printf("%d\\n",omega_value(atoi(argv[1])));return 0;}')
        cmd("cc","input.c","probe.c","-o","ref",cwd=d)
        cmd(omega,"c-native-x86_64","input.c","native.o",cwd=d)
        cmd("cc","probe.c","native.o","-o","native",cwd=d)
        for n in ["20","-10","0"]:assert cmd(d/"native",n,cwd=d)==cmd(d/"ref",n,cwd=d)==cmd(omega,"c-run","input.c",n,cwd=d)
        print("PASS native C runtime locals",flush=True)
        (d/"entry.s").write_text(".text\n.globl _start\n_start:\nmovabs $answer,%rax\nmov (%rax),%edi\nmov $60,%eax\nsyscall\n")
        (d/"value.s").write_text(".text\nnop\n.section .rodata\n.globl answer\nanswer:\n.long 42\n")
        for n in ["entry","value"]:cmd("as",n+".s","-o",n+".o",cwd=d)
        assert "R_X86_64_64" in cmd("readelf","-rW","entry.o",cwd=d)
        cmd("ld","entry.o","value.o","-o","system",cwd=d)
        cmd(omega,"elf-link-many","omega.elf","value.o","entry.o",cwd=d)
        (d/"omega.elf").chmod(0o700)
        for x in ["system","omega.elf"]:assert subprocess.run([str(d/x)],cwd=d,timeout=5).returncode==42
        print("PASS ELF rodata / ABS64 relocation",flush=True)
if __name__=="__main__":main()
