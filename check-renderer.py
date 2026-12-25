#!/usr/bin/env python3
"""Check actual WPE child processes of a synthetic Nimbra instance, never real mail."""
import argparse, os, pathlib, re, signal, subprocess, tempfile, time
p=argparse.ArgumentParser()
p.add_argument("program",type=pathlib.Path)
p.add_argument("--ci-container-fallback",action="store_true")
a=p.parse_args()
program=a.program.resolve()
lib=program.parent.parent/"lib/nimbra"
glue=lib/"libnimbra_wpe.so"
for f in (program,glue,lib/"libWPEWebKit-2.0.so.1",lib/"wpe-webkit-2.0/WPEWebProcess",lib/"wpe-webkit-2.0/WPENetworkProcess"):
    assert f.is_file(), f
marker=lambda f:set(re.findall(rb"nimbra-wpe-[0-9a-f]{16}",f.read_bytes()))
m=marker(program)
assert len(m)==1 and m==marker(glue), (m,marker(glue))
print("Matching build marker:",next(iter(m)).decode(),flush=True)
for f in [program,*[x for x in lib.rglob("*") if x.is_file() and not x.is_symlink() and (".so" in x.name or x.name.startswith("WPE") and x.name.endswith("Process"))]]:
    with f.open("rb") as stream:
        if stream.read(4)!=b"\x7fELF": continue
    r=subprocess.run(["ldd",str(f)],capture_output=True,text=True,timeout=30)
    assert r.returncode==0 and "not found" not in r.stdout+r.stderr, (str(f),r.stdout,r.stderr)
with tempfile.TemporaryDirectory(prefix="nimbra-first-email-") as work:
    w=pathlib.Path(work)
    env={k:v for k,v in os.environ.items() if not k.startswith(("NIMBRA_","XDG_","WEBKIT_")) and k not in ("DBUS_SESSION_BUS_ADDRESS","WAYLAND_DISPLAY","LD_LIBRARY_PATH","LD_PRELOAD","DISPLAY")}
    for d in ("home","data","config","cache","state","runtime"):
        (w/d).mkdir(mode=0o700)
    env.update(HOME=str(w/"home"),XDG_DATA_HOME=str(w/"data"),XDG_CONFIG_HOME=str(w/"config"),XDG_CACHE_HOME=str(w/"cache"),XDG_STATE_HOME=str(w/"state"),XDG_RUNTIME_DIR=str(w/"runtime"),NIMBRA_DEMO="1",NIMBRA_OPEN="0")
    # Match the upstream application's normal sandbox check. CI-only fallback never enters a package.
    probe=subprocess.run(["bwrap","--ro-bind","/","/","--unshare-all","true"],capture_output=True,timeout=10)
    if probe.returncode:
        if not a.ci_container_fallback: raise RuntimeError("Normal sandbox unavailable: "+probe.stderr.decode(errors="replace"))
        print("CI container only: sandbox unavailable; renderer test, not sandbox validation",flush=True)
        env["WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS"]="1"
    else:
        print("Testing with normal sandbox enabled",flush=True)
    rd,wr=os.pipe()
    xv=None; app=None
    def terminate(proc):
        if not proc: return
        try: os.killpg(proc.pid,signal.SIGTERM)
        except ProcessLookupError: pass
        try: proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid,signal.SIGKILL);proc.wait()
    try:
        xv=subprocess.Popen(["Xvfb","-displayfd",str(wr),"-screen","0","1440x900x24","-nolisten","tcp"],pass_fds=(wr,),start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        os.close(wr)
        import select
        if not select.select([rd],[],[],10)[0]: raise RuntimeError("Xvfb display not ready")
        display=os.read(rd,32).decode().strip()
        assert display.isdigit(),display
        env["DISPLAY"]=":"+display
        os.close(rd)
        with open(w/"nimbra.log","wb") as log:
            app=subprocess.Popen(["dbus-run-session","--",str(program)],env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            wanted={"WPEWebProcess","WPENetworkProcess"}
            def descendants(root):
                rows={}
                for path in pathlib.Path("/proc").glob("[0-9]*/status"):
                    try:
                        s=path.read_text();pid=int(path.parent.name);ppid=int(re.search(r"^PPid:\s+(\d+)",s,re.M)[1]);rows[pid]=ppid
                    except (OSError,ValueError,TypeError):pass
                seen={root}
                while True:
                    news={pid for pid,ppid in rows.items() if ppid in seen}-seen
                    if not news: return seen
                    seen.update(news)
            found=set()
            for _ in range(60):
                if app.poll() is not None:break
                found=set()
                for pid in descendants(app.pid):
                    try:
                        cmd=pathlib.Path(f"/proc/{pid}/cmdline").read_bytes().split(b"\0")[0].decode(errors="replace")
                        name=pathlib.Path(cmd).name
                        if name in wanted and "wpe-webkit-2.0/" in cmd:found.add(name)
                    except OSError:pass
                if found==wanted:break
                time.sleep(1)
            assert found==wanted, f"missing WPE children: {wanted-found}"
            print("Verified WPE children of tested process:",sorted(found),flush=True)
    except BaseException:
        for log in (w/"nimbra.log",w/"cache/nimbra/nimbra.log"):
            if log.is_file():print(log.read_text(errors="replace")[-5000:],flush=True)
        raise
    finally:
        terminate(app);terminate(xv)
