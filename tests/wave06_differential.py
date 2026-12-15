import pathlib,subprocess,tempfile,sys,struct,os
def cmd(*args,cwd):return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def reject(*args,cwd):
    p=subprocess.run([str(x) for x in args],cwd=cwd,capture_output=True,text=True,timeout=10)
    assert p.returncode!=0,(args,p.stdout,p.stderr)
    return p.stderr
def mutate_stackmap(data):
    # javac fixture with one appended integer local: mutate that verification type to null.
    pattern=b"\xfc\x00"
    # Parse constant pool and class/method attribute structures rather than guessing offsets.
    b=bytearray(data);p=8
    def u2(i):return struct.unpack_from(">H",b,i)[0]
    def u4(i):return struct.unpack_from(">I",b,i)[0]
    count=u2(p);p+=2;names={}
    for i in range(1,count):
        tag=b[p];p+=1
        if tag==1:
            n=u2(p);p+=2;names[i]=bytes(b[p:p+n]);p+=n
        elif tag in (3,9,10,12):p+=4
        elif tag in (7,8):p+=2
        else:raise AssertionError(tag)
    p+=6;n=u2(p);p+=2+2*n
    for _ in range(u2(p)):raise AssertionError("unexpected field")
    p+=2;methods=u2(p);p+=2
    for _ in range(methods):
        p+=6;n=u2(p);p+=2
        for _ in range(n):
            key=names[u2(p)];length=u4(p+2);q=p+6;p=q+length
            if key!=b"Code":continue
            q+=8+u4(q+4);q+=2+8*u2(q);ac=u2(q);q+=2
            for _ in range(ac):
                key=names[u2(q)];length=u4(q+2);start=q+6;q=start+length
                if key==b"StackMapTable":
                    frame=start+2
                    if b[frame]==252 and b[frame+3]==1:
                        b[frame+3]=5;return b
    raise AssertionError("expected append int frame not found")
def main():
    omega=pathlib.Path(sys.argv[1]).resolve();root=pathlib.Path(__file__).resolve().parents[1]
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        # Keep caller reference live across the call, then dereference it.
        (d/"Nested.java").write_text("public class Nested { int x; private static int alloc(){for(int i=0;i<1500;i++){Object o=new Object();}return 1;} public static int value(){Nested a=new Nested();a.x=41;int v=alloc();return a.x+v;} }")
        (d/"Probe.java").write_text("public class Probe { public static void main(String[] args){System.out.println(Nested.value());} }")
        cmd("javac","--release","8","Nested.java","Probe.java",cwd=d)
        assert cmd(omega,"class-run","Nested.class",cwd=d)==cmd("java","Probe",cwd=d)=="42"
        print("PASS nested-frame tracing GC",flush=True)
        (d/"Frames.java").write_text("public class Frames { public static int value(){int i=0;while(i<42){i++;}return i;} }")
        cmd("javac","--release","8","Frames.java",cwd=d)
        cmd(omega,"class-verify","Frames.class",cwd=d)
        (d/"Bad.class").write_bytes(mutate_stackmap((d/"Frames.class").read_bytes()))
        assert "stackmap" in reject(omega,"class-verify","Bad.class",cwd=d)
        print("PASS stackmap type mutation rejected",flush=True)
        (d/"entry.s").write_text(".text\n.globl _start\n_start:\naddl $1, answer(%rip)\nmov answer(%rip),%edi\nmov $60,%eax\nsyscall\n")
        (d/"value.s").write_text(".text\nnop\n.data\n.globl answer\nanswer:\n.long 41\n")
        for n in ["entry","value"]:cmd("as",n+".s","-o",n+".o",cwd=d)
        cmd(omega,"elf-link-many","omega.elf","entry.o","value.o",cwd=d);(d/"omega.elf").chmod(0o700)
        assert subprocess.run([str(d/"omega.elf")],cwd=d,timeout=5).returncode==42
        print("PASS writable ELF data execution",flush=True)
        (d/"Demo.java").write_text("public class Demo { public static int value(){return 42;} }")
        cmd(omega,"compile","Demo.java","demo.obc",cwd=d)
        for abi,machine in [("arm64-v8a","AArch64"),("x86_64","Advanced Micro Devices X86-64")]:
            cmd(omega,"android-object",abi,"demo.obc",abi+".o",cwd=d)
            assert machine in cmd("readelf","-h",abi+".o",cwd=d)
        cmd(omega,"jni-object","x86_64","demo.obc","jni.o",cwd=d)
        cmd("cc","-shared","jni.o","-o","libomega.so",cwd=d)
        (d/"omega").mkdir();(d/"omega/Probe.java").write_text("package omega; public class Probe { static native int value(); public static void main(String[] args){System.load(args[0]);System.out.println(value());} }")
        cmd("javac","--release","8","omega/Probe.java",cwd=d)
        assert cmd("java","-cp",".","omega.Probe",d/"libomega.so",cwd=d)=="42"
        print("PASS Android ELF object headers / Linux host JNI invocation",flush=True)
        # Synthetic provenance fixture verifies mutation detection only, not a genuine NDK.
        ndk=d/"ndk";base=ndk/"toolchains/llvm/prebuilt/linux-x86_64/sysroot"
        (base/"usr/include").mkdir(parents=True);(base/"usr/lib/aarch64-linux-android/24").mkdir(parents=True)
        (ndk/"source.properties").write_text("Pkg.Revision = fixture\n")
        (base/"usr/include/jni.h").write_text("fixture")
        lib=base/"usr/lib/aarch64-linux-android/24/libc.so";lib.write_bytes(b"fixture")
        args=[sys.executable,root/"tools/android_sysroot.py",ndk,"linux-x86_64","arm64-v8a","24"]
        cmd(*args,"--record","pins.json",cwd=d);cmd(*args,"--verify","pins.json",cwd=d)
        lib.write_bytes(b"changed");reject(*args,"--verify","pins.json",cwd=d)
        print("PASS synthetic sysroot hash replay / mutation detection",flush=True)
if __name__=="__main__":main()
