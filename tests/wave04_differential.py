import pathlib,subprocess,tempfile,sys
def cmd(*args,cwd):return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def main():
    omega=pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Fields.java").write_text("public class Fields { int x; public static int value(){Fields f=new Fields();f.x=42;for(int i=0;i<1500;i++){Object o=new Object();}return f.x;} }")
        (d/"Probe.java").write_text("public class Probe { public static void main(String[] args){System.out.println(Fields.value());} }")
        cmd("javac","--release","8","Fields.java","Probe.java",cwd=d)
        assert cmd(omega,"class-run","Fields.class",cwd=d)==cmd("java","Probe",cwd=d)=="42"
        print("PASS fields / stackmaps / GC roots",flush=True)
        (d/"input.c").write_text("int omega_value(int input){int v_x=input*2;v_x=v_x+2;return v_x;}")
        (d/"probe.c").write_text('#include <stdlib.h>\n#include <stdio.h>\nextern int omega_value(int);\nint main(int argc,char**argv){if(argc!=2)return 1;printf("%d\\n",omega_value(atoi(argv[1])));return 0;}')
        cmd("cc","input.c","probe.c","-o","ref",cwd=d)
        for n in ["20","-10","0"]:assert cmd(omega,"c-run","input.c",n,cwd=d)==cmd(d/"ref",n,cwd=d)
        print("PASS runtime C parameter and locals",flush=True)
        (d/"entry.s").write_text(".text\n.globl _start\n_start:\ncall middle\nmov %eax,%edi\nmov $60,%eax\nsyscall\n")
        (d/"middle.s").write_text(".text\n.globl middle\nmiddle:\ncall omega_value\nret\n")
        (d/"value.s").write_text(".text\n.globl omega_value\nomega_value:\nmov $42,%eax\nret\n")
        for n in ["entry","middle","value"]:cmd("as",n+".s","-o",n+".o",cwd=d)
        cmd("ld","entry.o","middle.o","value.o","-o","system",cwd=d)
        cmd(omega,"elf-link-many","omega.elf","middle.o","value.o","entry.o",cwd=d)
        (d/"omega.elf").chmod(0o700)
        for x in ["system","omega.elf"]:assert subprocess.run([str(d/x)],cwd=d,timeout=5).returncode==42
        print("PASS three-object symbol resolution and link",flush=True)
if __name__=="__main__":main()
