"""Offline sysroot provenance inventory/replay. No downloads or device access."""
import argparse,hashlib,json,pathlib,re,sys
TRIPLES={"arm64-v8a":"aarch64-linux-android","x86_64":"x86_64-linux-android"}
MAX_FILE=64*1024*1024
def digest(root,rel):
    path=root.joinpath(rel)
    if not path.resolve().is_relative_to(root):raise ValueError("path escapes NDK")
    if not path.is_file() or path.stat().st_size>MAX_FILE:raise ValueError("missing or oversized file: "+rel)
    h=hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda:stream.read(65536),b""):h.update(chunk)
    return h.hexdigest()
def inventory(root,host,abi,api):
    root=root.resolve(strict=True)
    if host not in ("linux-x86_64","darwin-x86_64","windows-x86_64"):raise ValueError("unsupported NDK host tag")
    if abi not in TRIPLES or not 21<=api<=100:raise ValueError("unsupported ABI/API policy")
    prefix=f"toolchains/llvm/prebuilt/{host}/sysroot"
    files=["source.properties",f"{prefix}/usr/include/jni.h",f"{prefix}/usr/lib/{TRIPLES[abi]}/{api}/libc.so"]
    hashes={p:digest(root,p) for p in files}
    revision=re.search(r"^Pkg.Revision\s*=\s*([^\r\n]+)",(root/"source.properties").read_text(),re.M)
    if not revision:raise ValueError("missing NDK revision")
    return {"schema":1,"revision":revision.group(1).strip(),"host":host,"abi":abi,"api":api,"sha256":hashes}
def main():
    p=argparse.ArgumentParser();p.add_argument("ndk",type=pathlib.Path);p.add_argument("host");p.add_argument("abi");p.add_argument("api",type=int)
    mode=p.add_mutually_exclusive_group(required=True);mode.add_argument("--record",type=pathlib.Path);mode.add_argument("--verify",type=pathlib.Path);a=p.parse_args()
    actual=inventory(a.ndk,a.host,a.abi,a.api)
    if a.record:
        with a.record.open("x",encoding="utf-8") as out:json.dump(actual,out,sort_keys=True,indent=2);out.write("\n")
        print("Recorded local hashes; not an authenticated vendor manifest.")
    else:
        if a.verify.stat().st_size>65536:raise ValueError("manifest size limit")
        if json.loads(a.verify.read_text())!=actual:raise ValueError("NDK provenance mismatch")
        print("PASS local NDK hash replay (not vendor authenticity)")
if __name__=="__main__":
    try:main()
    except (ValueError,OSError) as exc:sys.exit(str(exc))
