import pathlib,subprocess,tempfile,sys,struct
def cmd(*args,cwd):return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def main():
    omega=pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Refs.java").write_text("public class Refs {int x; private static int get(Refs r,Object o){if(o==null)return r.x;return 0;} public static int value(){Refs r=new Refs();r.x=42;return get(r,null);} }")
        (d/"Catch.java").write_text("public class Catch {public static int value(){int z=0;try{return 1/z;}catch(ArithmeticException e){return 42;}}}")
        (d/"Probe.java").write_text("public class Probe {public static void main(String[] args)throws Exception{System.out.println(Class.forName(args[0]).getMethod(\"value\").invoke(null));}}")
        cmd("javac","--release","8","Refs.java","Catch.java","Probe.java",cwd=d)
        for n in ["Refs","Catch"]:
            assert cmd(omega,"class-run",n+".class",cwd=d)==cmd("java","Probe",n,cwd=d)=="42"
            print("PASS JVM",n,flush=True)
        (d/"entry.s").write_text(".text\n.globl _start\n_start:\nmov answer(%rip),%edi\ntest %edi,%edi\njnz fail\nmovl $42,answer(%rip)\nmov answer(%rip),%edi\njmp done\nfail:\nmov $1,%edi\ndone:\nmov $60,%eax\nsyscall\n")
        # Use numeric labels to avoid local symbols unsupported by OMEGA.
        p=d/"entry.s";p.write_text(p.read_text().replace("jnz fail","jnz 1f").replace("jmp done","jmp 2f").replace("fail:","1:").replace("done:","2:"))
        (d/"value.s").write_text(".text\nnop\n.bss\n.p2align 4\n.globl answer\nanswer:\n.zero 16\n")
        for n in ["entry","value"]:cmd("as",n+".s","-o",n+".o",cwd=d)
        cmd("ld","entry.o","value.o","-o","system",cwd=d)
        cmd(omega,"elf-link-many","omega.elf","entry.o","value.o",cwd=d);(d/"omega.elf").chmod(0o700)
        for n in ["system","omega.elf"]:assert subprocess.run([str(d/n)],cwd=d,timeout=5).returncode==42
        b=(d/"omega.elf").read_bytes();off=struct.unpack_from("<Q",b,32)[0];count=struct.unpack_from("<H",b,56)[0]
        assert any(struct.unpack_from("<IIQQQQQQ",b,off+56*i)[0:2]==(1,6) and struct.unpack_from("<Q",b,off+56*i+32)[0]==0 and struct.unpack_from("<Q",b,off+56*i+40)[0]>=16 for i in range(count))
        print("PASS ELF BSS zero initialization and writable memory",flush=True)
if __name__=="__main__":main()
