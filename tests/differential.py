"""External reference tools are test oracles only. Run on Linux x86_64."""
import pathlib, subprocess, tempfile, platform, sys
def cmd(*args, cwd):
    return subprocess.check_output([str(a) for a in args], cwd=cwd, text=True, timeout=30).strip()
def main():
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise RuntimeError("native differential requires Linux x86_64")
    omega = pathlib.Path(sys.argv[1]).resolve()
    expressions = ["(2+5)*6", "-(32768+500000)", "2147483647+1", "65536*65536", "9-3-2", "100000+100000"]
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Probe.java").write_text('public class Probe { public static void main(String[] args) throws Exception { System.out.println(Class.forName(args[0]).getMethod("value").invoke(null)); } }', encoding="utf-8")
        (d/"native.c").write_text('#include <stdio.h>\nextern int omega_value(void);\nint main(void){printf("%d\\n",omega_value());return 0;}\n', encoding="utf-8")
        cmd("javac","--release","8","Probe.java",cwd=d)
        for i,expr in enumerate(expressions):
            name=f"Ref{i}"; generated=f"Omega{i}"
            (d/f"{name}.java").write_text(f"public class {name} {{ public static int value() {{ return {expr}; }} }}",encoding="utf-8")
            cmd("javac","--release","8",f"{name}.java",cwd=d)
            ref=cmd("java","-cp",".","Probe",name,cwd=d)
            cmd(omega,"compile",f"{name}.java",f"{i}.obc",cwd=d)
            assert cmd(omega,"run",f"{i}.obc",cwd=d)==ref
            cmd(omega,"class-emit",f"{i}.obc",generated,f"{generated}.class",cwd=d)
            assert cmd("java","-Xverify:all","-cp",".","Probe",generated,cwd=d)==ref
            cmd(omega,"class-import",f"{name}.class",f"import{i}.obc",cwd=d)
            assert cmd(omega,"run",f"import{i}.obc",cwd=d)==ref
            cmd(omega,"elf-x86_64",f"{i}.obc",f"{i}.o",cwd=d)
            cmd("cc","native.c",f"{i}.o","-o",f"native{i}",cwd=d)
            assert cmd(d/f"native{i}",cwd=d)==ref
            print(f"PASS Java source / JVM emit / JVM import / ELF native: {expr} = {ref}",flush=True)
        for i,expr in enumerate(["(2+5)*6","-(32768+500000)","9-3-2"]):
            (d/"input.c").write_text(f"int omega_value(void) {{ return {expr}; }}",encoding="utf-8")
            cmd("cc","native.c","input.c","-o",f"cref{i}",cwd=d)
            ref=cmd(d/f"cref{i}",cwd=d)
            cmd(omega,"c-compile","input.c",f"c{i}.obc",cwd=d)
            assert cmd(omega,"run",f"c{i}.obc",cwd=d)==ref
            cmd(omega,"elf-x86_64",f"c{i}.obc",f"c{i}.o",cwd=d)
            cmd("cc","native.c",f"c{i}.o","-o",f"cactual{i}",cwd=d)
            assert cmd(d/f"cactual{i}",cwd=d)==ref
            print(f"PASS C frontend / ELF native: {expr} = {ref}",flush=True)
if __name__=="__main__": main()
