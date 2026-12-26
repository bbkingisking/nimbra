#!/usr/bin/env python3
"""Exercise the candidate's real Linux trayless close/reopen/quit with a synthetic staged update.
The staged tree is another copy of this exact candidate with one extra marker, not a future published release.
All files, X11 windows, D-Bus, cache, and sample mail belong only to this disposable CI test.
"""
import argparse, hashlib, os, pathlib, re, select, signal, subprocess, tempfile, time

p=argparse.ArgumentParser()
p.add_argument("archive",type=pathlib.Path)
p.add_argument("version")
a=p.parse_args()
archive=a.archive.resolve()
assert re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+",a.version)
major,minor,patch=map(int,a.version.split("."))
new_version=f"{major}.{minor}.{patch+1}"
control=pathlib.Path(__file__).resolve().parent

def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest() if hasattr(hashlib,"file_digest") else hashlib.sha256(f.read()).hexdigest()

def wait_for(predicate,description,seconds=40):
    until=time.monotonic()+seconds
    while time.monotonic()<until:
        v=predicate()
        if v:
            return v
        time.sleep(.25)
    raise RuntimeError("Timed out: "+description)

def terminate(proc):
    if proc is None: return
    try: os.killpg(proc.pid,signal.SIGTERM)
    except ProcessLookupError: pass
    try: proc.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(proc.pid,signal.SIGKILL);proc.wait()

with tempfile.TemporaryDirectory(prefix="nimbra-trayless-") as work:
    w=pathlib.Path(work)
    env={k:v for k,v in os.environ.items() if not k.startswith(("NIMBRA_","XDG_","WEBKIT_")) and k not in ("WAYLAND_DISPLAY","LD_LIBRARY_PATH","LD_PRELOAD","DISPLAY","XAUTHORITY")}
    for d in ("home","data","config","cache","state","runtime","installed"):
        (w/d).mkdir(mode=0o700)
    env.update(HOME=str(w/"home"),XDG_DATA_HOME=str(w/"data"),XDG_CONFIG_HOME=str(w/"config"),XDG_CACHE_HOME=str(w/"cache"),XDG_STATE_HOME=str(w/"state"),XDG_RUNTIME_DIR=str(w/"runtime"),NIMBRA_DEMO="1",NIMBRA_OPEN="0",NIMBRA_X11="1")
    assert env.get("DBUS_SESSION_BUS_ADDRESS"), "run this inside dbus-run-session"
    def run(*cmd,**kwargs):
        return subprocess.run(cmd,env=env,check=True,text=True,capture_output=True,timeout=10,**kwargs)
    assert run("gdbus","call","--session","--dest","org.freedesktop.DBus","--object-path","/org/freedesktop/DBus","--method","org.freedesktop.DBus.NameHasOwner","org.kde.StatusNotifierWatcher").stdout.strip()=="(false,)", "tray owner unexpectedly present"
    # Two independent extractions into this private temporary prefix/cache. Stage before app
    # startup so its real update_ready field is initialized from the fork's actual staged path.
    installed=w/"installed"
    stage=w/"cache/nimbra/update-bbkingisking-github"
    stage.mkdir(parents=True)
    for target in (installed,stage):
        subprocess.run(["tar","-xzf",str(archive),"--strip-components=1","-C",str(target)],check=True,timeout=120)
    program=installed/"bin/nimbra"
    marker="ci-synthetic-trayless-swap-marker"
    (stage/"lib/nimbra"/marker).write_text("candidate lifecycle fixture only\n")
    (stage/"version").write_text(new_version)
    expected_bin=sha(stage/"bin/nimbra")
    expected_glue=sha(stage/"lib/nimbra/libnimbra_wpe.so")
    assert sha(program)==expected_bin
    assert not (installed/"lib/nimbra"/marker).exists()
    rd,wr=os.pipe()
    xv=wm=app=None
    def windows():
        try:
            rows=run("wmctrl","-lp").stdout.splitlines()
        except subprocess.CalledProcessError:
            return []
        return [r.split(None,4) for r in rows if r.strip()]
    def main_window():
        rows=windows()
        # The isolated X server has no other GUI app. Use PID if supplied; otherwise require
        # a single managed top-level window on that server.
        own=[r for r in rows if len(r)>=3 and r[2]==str(app.pid)]
        if len(own)==1: return own[0][0]
        if len(rows)==1 and rows[0][2] in ("0",str(app.pid)): return rows[0][0]
        return None
    try:
        xv=subprocess.Popen(["Xvfb","-displayfd",str(wr),"-screen","0","1440x900x24","-nolisten","tcp"],pass_fds=(wr,),start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        os.close(wr)
        assert select.select([rd],[],[],10)[0],"Xvfb display not ready"
        display=os.read(rd,32).decode().strip()
        os.close(rd)
        assert display.isdigit(),display
        env["DISPLAY"]=":"+display
        wm=subprocess.Popen(["openbox","--sm-disable"],env=env,start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        def wm_ready():
            try: return "Openbox" in run("wmctrl","-m").stdout
            except subprocess.CalledProcessError: return False
        wait_for(wm_ready,"window manager ready",15)
        log=w/"app.log"
        with log.open("wb") as stream:
            app=subprocess.Popen([str(program)],env=env,start_new_session=True,stdout=stream,stderr=subprocess.STDOUT)
            first=wait_for(main_window,"candidate main window")
            assert app.poll() is None
            # Let the sample mail finish opening before the close request. This is a genuine
            # WM_DELETE_WINDOW, not destroy-window or process termination.
            time.sleep(2)
            run("wmctrl","-ic",first)
            wait_for(lambda:not windows(),"main window closes without tray")
            assert app.poll() is None,"window close quit the candidate"
            time.sleep(2)
            assert app.poll() is None and (stage/"bin/nimbra").is_file()
            assert (stage/"lib/nimbra"/marker).is_file()
            assert not (installed/"lib/nimbra"/marker).exists()
            print("Trayless window close: same PID and staged payload remain",flush=True)
            reopened=run(str(program))
            second=wait_for(main_window,"second launch reopens existing instance")
            assert app.poll() is None
            run("wmctrl","-ia",second)
            run("xdotool","windowactivate","--sync",second)
            run("xdotool","key","--clearmodifiers","ctrl+q")
            assert app.wait(timeout=40)==0,"Ctrl+Q did not quit cleanly"
            wait_for(lambda:(installed/"lib/nimbra"/marker).is_file() and not (stage/"bin").exists(),"quit applies synthetic staged tree",30)
            assert sha(program)==expected_bin and sha(installed/"lib/nimbra/libnimbra_wpe.so")==expected_glue
            assert not (installed/"lib/nimbra.old").exists()
            print("Ctrl+Q quit and applied complete synthetic staged tree; candidate bytes verified",flush=True)
    except BaseException:
        for log in (w/"app.log",w/"cache/nimbra/nimbra.log"):
            if log.is_file(): print(log.read_text(errors="replace")[-6000:],flush=True)
        try: print("Managed windows:",windows(),flush=True)
        except Exception: pass
        raise
    finally:
        terminate(app);terminate(wm);terminate(xv)
    # Independent clean profile, same updated install, full normal-sandbox renderer proof.
    subprocess.run(["python3",str(control/"check-renderer.py"),str(program)],check=True,timeout=120)
    print("Next launch after trayless quit uses working sandboxed WebKit",flush=True)
