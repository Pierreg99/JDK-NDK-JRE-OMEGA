"""Fixed fixtures only; independent linker is never used to execute untrusted files."""
import pathlib,subprocess,tempfile,sys
def cmd(*args,cwd):
    return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def main():
    omega=pathlib.Path(sys.argv[1]).resolve()
    cases=[
        "public static int value(){int sum=0;for(int i=0;i<7;i++){sum+=i;}return sum*2;}",
        "private static int twice(int n){return n*2;} public static int value(){int x=21;return twice(x);}",
        "public static int value(){Object o=new Object();if(o==null)return 0;return 42;}",
        "public static int value(){int x=100000; if(x>0)return x-99958;return 0;}",
    ]
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Probe.java").write_text('public class Probe { public static void main(String[] args) throws Exception { System.out.println(Class.forName(args[0]).getMethod("value").invoke(null)); } }')
        cmd("javac","--release","8","Probe.java",cwd=d)
        for i,body in enumerate(cases):
            n=f"Case{i}";(d/f"{n}.java").write_text(f"public class {n} {{ {body} }}")
            cmd("javac","--release","8",f"{n}.java",cwd=d)
            ref=cmd("java","-cp",".","Probe",n,cwd=d)
            actual=cmd(omega,"class-run",f"{n}.class",cwd=d)
            assert actual==ref,(actual,ref);print(f"PASS extended JVM case {i}: {actual}",flush=True)
        (d/"Loop.java").write_text("public class Loop { public static int value(){while(true){} } }")
        cmd("javac","--release","8","Loop.java",cwd=d)
        bad=subprocess.run([str(omega),"class-run","Loop.class"],cwd=d,capture_output=True,text=True,timeout=5)
        assert bad.returncode!=0 and "instruction budget exceeded" in bad.stderr
        print("PASS JVM fuel limit",flush=True)
        (d/"input.c").write_text("int omega_value(void){int a=6;int b=a+1;a=b*6;return a;}")
        (d/"probe.c").write_text("extern int omega_value(void); int main(void){return omega_value();}")
        cmd("cc","input.c","probe.c","-o","ref",cwd=d)
        expected=subprocess.run([str(d/"ref")],cwd=d,timeout=5).returncode
        cmd(omega,"c-compile","input.c","c.obc",cwd=d)
        cmd(omega,"elf-x86_64","c.obc","value.o",cwd=d)
        cmd(omega,"elf-entry","entry.o",cwd=d)
        assert "R_X86_64_PC32" in cmd("readelf","-rW","entry.o",cwd=d)
        cmd("ld","entry.o","value.o","-o","system",cwd=d)
        cmd(omega,"elf-link","entry.o","value.o","omega.elf",cwd=d)
        (d/"omega.elf").chmod(0o700)
        for x in ["system","omega.elf"]:
            assert subprocess.run([str(d/x)],cwd=d,timeout=5).returncode==expected==42
        print("PASS C locals / PC32 relocation / system and independent link execution",flush=True)
if __name__=="__main__":main()
