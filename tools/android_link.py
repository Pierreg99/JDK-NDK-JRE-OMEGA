"""Cross-link fixed JNI fixtures using a preinstalled NDK, never downloading tools.
Optional independently supplied manifests establish selected-file integrity, not full vendor trust.
"""
import os,pathlib,subprocess,tempfile,sys,json,hashlib
from android_sysroot import inventory,digest
def call(*args,cwd):
    return subprocess.check_output([str(x) for x in args],cwd=cwd,text=True,timeout=40).strip()
def main():
    omega=pathlib.Path(sys.argv[1]).resolve()
    root=os.environ.get("ANDROID_NDK_HOME") or os.environ.get("ANDROID_NDK_ROOT") or os.environ.get("ANDROID_NDK_LATEST_HOME")
    if not root:
        print("BLOCKED Android cross-link: no preinstalled NDK environment");return
    root=pathlib.Path(root).resolve(strict=True)
    host="linux-x86_64";binpath=root/"toolchains/llvm/prebuilt"/host/"bin"
    if not binpath.is_dir():raise ValueError("NDK toolchain directory missing")
    with tempfile.TemporaryDirectory() as work:
        d=pathlib.Path(work)
        (d/"Demo.java").write_text("public class Demo { public static int value(){return 42;} }")
        call(omega,"compile","Demo.java","demo.obc",cwd=d)
        # Exact preinstalled revision and selected-file hashes logged; no self-pin authenticity claim.
        for abi,triple in [("arm64-v8a","aarch64-linux-android"),("x86_64","x86_64-linux-android")]:
            api=24;manifest=inventory(root,host,abi,api)
            pin_dir=os.environ.get("OMEGA_NDK_PIN_DIR")
            if pin_dir:
                pin=pathlib.Path(pin_dir)/f"{abi}-{api}.json"
                if pin.stat().st_size>65536 or json.loads(pin.read_text())!=manifest:raise ValueError("trusted sysroot pin mismatch")
                print("PASS supplied selected-file pin replay",abi,flush=True)
            else:print("NOT_RUN independent vendor pin verification",abi,flush=True)
            print("NDK inventory",json.dumps(manifest,sort_keys=True),flush=True)
            clang=binpath/f"{triple}{api}-clang"
            if not clang.is_file() or not clang.resolve().is_relative_to(root):raise ValueError("missing NDK clang")
            print(call(clang,"--version",cwd=d),flush=True)
            call(omega,"jni-object",abi,"demo.obc",abi+".o",cwd=d)
            # Compile a real NDK header fixture to ensure jni.h and platform headers are usable.
            (d/"contract.c").write_text('#include <jni.h>\n_Static_assert(sizeof(jint)==4,"JNI jint width");\nextern jint Java_omega_Probe_value(JNIEnv*,jclass);\n')
            call(clang,"-c","contract.c","-o",abi+"-contract.o",cwd=d)
            out=d/(abi+".so")
            call(clang,"-shared","-Wl,--no-undefined","-Wl,-z,noexecstack",abi+".o",abi+"-contract.o","-o",out,cwd=d)
            header=call("readelf","-h",out,cwd=d);symbols=call("readelf","--dyn-syms","--wide",out,cwd=d)
            machine="AArch64" if abi=="arm64-v8a" else "Advanced Micro Devices X86-64"
            if machine not in header or "DYN" not in header or "Java_omega_Probe_value" not in symbols:raise ValueError("Android shared object mismatch")
            print("PASS preinstalled NDK cross-link",abi,"sha256",hashlib.sha256(out.read_bytes()).hexdigest(),flush=True)
        print("NOT_RUN Android device loading / JNI invocation",flush=True)
if __name__=="__main__":main()
