"""Run generated AArch64 words as a linked Mach-O function on Apple Silicon only."""
import pathlib,platform,subprocess,tempfile,sys,struct
def cmd(*args,cwd):return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=30).strip()
def main():
    if platform.system()!="Darwin" or platform.machine()!="arm64":raise RuntimeError("ARM64 macOS required")
    omega=pathlib.Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"probe.c").write_text('#include <stdio.h>\nextern int omega_value(void);\nint main(void){printf("%d\\n",omega_value());return 0;}')
        for i,expr in enumerate(["(2+5)*6","-(32768+500000)","2147483647+1","65536*65536","9-3-2","100000+100000"]):
            (d/"Demo.java").write_text(f"public class Demo {{ public static int value() {{ return {expr}; }} }}")
            cmd(omega,"compile","Demo.java",f"{i}.obc",cwd=d)
            ref=cmd(omega,"run",f"{i}.obc",cwd=d)
            cmd(omega,"native-aarch64",f"{i}.obc",f"{i}.bin",cwd=d)
            data=(d/f"{i}.bin").read_bytes()
            (d/"function.s").write_text(".text\n.p2align 2\n.globl _omega_value\n_omega_value:\n"+"".join(f".long 0x{w[0]:08x}\n" for w in struct.iter_unpack("<I",data)))
            cmd("clang","-arch","arm64","probe.c","function.s","-o",f"native{i}",cwd=d)
            assert cmd(d/f"native{i}",cwd=d)==ref
            print(f"PASS native ARM64 case {i}: {ref}",flush=True)
if __name__=="__main__":main()
