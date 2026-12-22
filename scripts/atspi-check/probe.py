#!/usr/bin/env python3
"""Inspect and drive an app through the real AT-SPI stack (what Orca sees).

Runs only inside the private session of scripts/atspi-check/check.sh (`check.sh probe ...`),
never on the desktop's own bus. Commands:

  apps                                list applications on the bus
  dump [SEL] [--depth N] [--json]     the tree under SEL (default: the app)
  find [--role R] [--name RE] [--id ID] [--state S]   matching nodes, one line each
  focus                               nodes whose state set has `focused`
  act SEL [ACTION] [--watch S]        doAction (default the first) and report the
                                      events and the tree changes during S seconds
  grab SEL [--watch S]                Component.grab_focus (AccessKit's Focus action)
  scroll SEL [--watch S]              Component.scroll_to (AccessKit's ScrollIntoView)
  watch [--seconds S]                 print events (focus, state, name, children, announce)

SEL: a path of child indices from the app ("0/2/1"), "id:<accessible id>",
"name:<regex>", or "role:<role>/name:<regex>" (first match, depth first).
--app NAME picks the application (default: nimbra).
"""
import argparse, json, os, re, sys, time, warnings
warnings.filterwarnings("ignore")


def private_session_only():
    """Refuse to run on any bus but the check's own: the real desktop is never touched."""
    run = os.environ.get("ATSPI_CHECK_RUN", "")
    if not run or os.environ.get("DBUS_SESSION_BUS_ADDRESS") != f"unix:path={run}/run/bus":
        sys.exit("refusing: run through scripts/atspi-check/check.sh (its private session only)")


private_session_only()

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib

Atspi.init()


def app_named(name):
    desk = Atspi.get_desktop(0)
    for i in range(desk.get_child_count()):
        a = desk.get_child_at_index(i)
        if a and name.lower() in (a.get_name() or "").lower():
            return a
    return None


def safe(f, default=None):
    try:
        return f()
    except Exception:
        return default


def states(acc):
    ss = safe(acc.get_state_set)
    if not ss:
        return []
    return sorted(Atspi.StateType(s).value_nick for s in ss.get_states())


def actions(acc):
    act = safe(acc.get_action_iface)
    if not act:
        return []
    return [safe(lambda i=i: Atspi.Action.get_action_name(act, i), "?") for i in range(safe(act.get_n_actions, 0))]


def value(acc):
    v = safe(acc.get_value_iface)
    if not v:
        return None
    # Through Atspi.Value: the node's own get_text is the Text interface's.
    V = Atspi.Value
    return {"cur": safe(lambda: V.get_current_value(v)), "min": safe(lambda: V.get_minimum_value(v)),
            "max": safe(lambda: V.get_maximum_value(v)), "text": safe(lambda: V.get_text(v))}


def text(acc, limit=400):
    t = safe(acc.get_text_iface)
    if not t:
        return None
    n = safe(t.get_character_count, 0)
    s = safe(lambda: t.get_text(0, min(n, limit)), "")
    return s + ("…" if n > limit else "")


def node_info(acc, path):
    d = {
        "path": path,
        "role": safe(acc.get_role_name, "?"),
        "name": safe(acc.get_name, ""),
        "description": safe(acc.get_description, ""),
        "id": safe(acc.get_accessible_id, ""),
        "states": states(acc),
        "attributes": safe(acc.get_attributes, {}) or {},
        "actions": actions(acc),
        "children": safe(acc.get_child_count, 0),
    }
    v = value(acc)
    if v:
        d["value"] = v
    t = text(acc)
    if t is not None:
        d["text"] = t
        ti = acc.get_text_iface()
        d["caret"] = safe(ti.get_caret_offset)
    ext = safe(lambda: acc.get_extents(Atspi.CoordType.WINDOW))
    if ext:
        d["extents"] = [ext.x, ext.y, ext.width, ext.height]
    return d


def walk(acc, path="", depth=99):
    info = node_info(acc, path)
    kids = []
    if depth > 0:
        for i in range(safe(acc.get_child_count, 0)):
            c = safe(lambda: acc.get_child_at_index(i))
            if c is not None:
                kids.append(walk(c, f"{path}/{i}" if path else str(i), depth - 1))
    info["kids"] = kids
    return info


def flat(tree):
    yield tree
    for k in tree["kids"]:
        yield from flat(k)


def line(n, indent=0):
    bits = [f'{"  " * indent}[{n["path"] or "app"}] {n["role"]}']
    if n["name"]:
        bits.append(json.dumps(n["name"], ensure_ascii=False))
    if n["description"]:
        bits.append("desc=" + json.dumps(n["description"], ensure_ascii=False))
    if n["id"]:
        bits.append("id=" + n["id"])
    interesting = [s for s in n["states"] if s not in ("enabled", "sensitive", "visible", "showing")]
    missing = [s for s in ("enabled", "sensitive", "showing") if s not in n["states"]]
    if interesting:
        bits.append("{" + ",".join(interesting) + "}")
    if missing:
        bits.append("NOT{" + ",".join(missing) + "}")
    if n["attributes"]:
        bits.append("attrs=" + json.dumps(n["attributes"], ensure_ascii=False, sort_keys=True))
    if n["actions"]:
        bits.append("actions=" + ",".join(n["actions"]))
    if "value" in n:
        bits.append("value=" + json.dumps(n["value"]))
    if "text" in n and (n["text"] != n["name"] or n.get("caret", -1) >= 0):
        bits.append("text=" + json.dumps(n["text"][:160], ensure_ascii=False))
        if n.get("caret") is not None and n["caret"] >= 0:
            bits.append(f'caret={n["caret"]}')
    return " ".join(bits)


def print_tree(t, indent=0):
    print(line(t, indent))
    for k in t["kids"]:
        print_tree(k, indent + 1)


def node_matches(acc, crit):
    if "id" in crit and safe(acc.get_accessible_id, "") != crit["id"]:
        return False
    if "role" in crit and safe(acc.get_role_name, "") != crit["role"]:
        return False
    if "name" in crit and not re.search(crit["name"], safe(acc.get_name, "") or ""):
        return False
    if "state" in crit and crit["state"] not in states(acc):
        return False
    return True


def search(acc, path, crit):
    if path and node_matches(acc, crit):
        return acc, path
    for i in range(safe(acc.get_child_count, 0)):
        c = safe(lambda: acc.get_child_at_index(i))
        if c is None:
            continue
        r = search(c, f"{path}/{i}" if path else str(i), crit)
        if r:
            return r
    return None


def resolve(app, sel):
    if sel in (None, "", "app"):
        return app, ""
    if re.fullmatch(r"\d+(/\d+)*", sel):
        acc = app
        for i in sel.split("/"):
            acc = acc.get_child_at_index(int(i))
        return acc, sel
    crit = {}
    for part in sel.split("/"):
        k, _, v = part.partition(":")
        crit[k] = v
    hit = search(app, "", crit)
    if hit is None:
        sys.exit(f"no node matches {sel}")
    return hit


def path_of(acc):
    parts = []
    cur = acc
    for _ in range(200):
        parent = safe(cur.get_parent)
        if parent is None or safe(parent.get_role) == Atspi.Role.DESKTOP_FRAME:
            break
        parts.append(str(safe(cur.get_index_in_parent, -1)))
        cur = parent
    return "/".join(reversed(parts))


EVENTS = [
    "focus:", "object:state-changed", "object:property-change",
    "object:children-changed", "object:active-descendant-changed",
    "object:announcement", "object:text-changed", "object:text-caret-moved",
    "object:selection-changed", "object:visible-data-changed", "window:",
]


class Recorder:
    def __init__(self, app_name, quiet_children=False):
        self.app_name = app_name
        self.quiet_children = quiet_children
        self.events = []
        self.t0 = time.monotonic()
        self.listener = Atspi.EventListener.new(self.on_event)
        for e in EVENTS:
            self.listener.register(e)

    def on_event(self, ev):
        src = ev.source
        if self.quiet_children and ev.type.startswith(("object:children-changed", "object:bounds-changed")):
            # Each lookup is a D-Bus round trip: just count these (a new thread adds hundreds).
            self.events.append({"t": 0, "type": ev.type, "detail1": ev.detail1, "detail2": ev.detail2,
                                "data": None, "src_role": "", "src_name": "", "src_id": "", "src_path": ""})
            return
        app = safe(lambda: src.get_application())
        if app is not None and self.app_name.lower() not in (safe(app.get_name, "") or "").lower():
            return
        any_data = ev.any_data
        if isinstance(any_data, Atspi.Accessible):
            any_data = f'{safe(any_data.get_role_name)} "{safe(any_data.get_name, "")}"'
        rec = {
            "t": round(time.monotonic() - self.t0, 3), "type": ev.type,
            "detail1": ev.detail1, "detail2": ev.detail2,
            "data": any_data if isinstance(any_data, (str, int, float, bool, type(None))) else str(any_data),
            "src_role": safe(src.get_role_name, "?"), "src_name": safe(src.get_name, ""),
            "src_id": safe(src.get_accessible_id, ""), "src_path": path_of(src),
        }
        self.events.append(rec)
        if self.quiet_children and ev.type.startswith("object:children-changed"):
            return
        print(f'  {rec["t"]:7.3f} {ev.type} d1={ev.detail1} d2={ev.detail2} '
              f'data={json.dumps(rec["data"], ensure_ascii=False)[:120]} <- [{rec["src_path"]}] '
              f'{rec["src_role"]} {json.dumps(rec["src_name"], ensure_ascii=False)[:80]}'
              + (f' id={rec["src_id"]}' if rec["src_id"] else ""), flush=True)

    def run(self, seconds):
        loop = GLib.MainLoop()
        GLib.timeout_add(int(seconds * 1000), loop.quit)
        loop.run()

    def close(self):
        for e in EVENTS:
            self.listener.deregister(e)


def report_duplicates(events):
    seen = {}
    for e in events:
        if e["type"].startswith(("object:announcement", "focus", "object:state-changed:focused",
                                 "object:active-descendant")):
            key = (e["type"], e["detail1"], e["src_path"], e["src_name"], str(e["data"]))
            seen[key] = seen.get(key, 0) + 1
    dups = {k: v for k, v in seen.items() if v > 1}
    for k, v in dups.items():
        print(f"  DUPLICATE x{v}: {k}")
    kinds = {}
    for e in events:
        kinds[e["type"]] = kinds.get(e["type"], 0) + 1
    print("  event counts:", json.dumps(kinds))
    return dups


def diff(before, after):
    b = {n["path"]: line(n) for n in flat(before)}
    a = {n["path"]: line(n) for n in flat(after)}
    for p in sorted(set(b) | set(a), key=lambda p: [int(x) for x in p.split("/") if x]):
        if b.get(p) != a.get(p):
            if p in b:
                print("  - " + b[p])
            if p in a:
                print("  + " + a[p])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cmd")
    ap.add_argument("sel", nargs="?")
    ap.add_argument("action", nargs="?")
    ap.add_argument("--app", default="nimbra")
    ap.add_argument("--depth", type=int, default=99)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--watch", type=float, default=1.5)
    ap.add_argument("--seconds", type=float, default=5)
    ap.add_argument("--wait", type=float, default=0, help="wait up to S seconds for the app")
    ap.add_argument("--role"); ap.add_argument("--name"); ap.add_argument("--id"); ap.add_argument("--state")
    ap.add_argument("--diff-root", help="SEL whose subtree is diffed after act (default: app)")
    ap.add_argument("--quiet-children", action="store_true", help="don't print children-changed")
    a = ap.parse_args()

    if a.cmd == "apps":
        desk = Atspi.get_desktop(0)
        for i in range(desk.get_child_count()):
            c = desk.get_child_at_index(i)
            print(i, safe(c.get_name), safe(c.get_toolkit_name), safe(c.get_process_id),
                  "windows:", safe(c.get_child_count))
        return

    deadline = time.monotonic() + a.wait
    app = app_named(a.app)
    while app is None and time.monotonic() < deadline:
        time.sleep(0.5)
        app = app_named(a.app)
    if app is None:
        sys.exit(f"no application named {a.app} on the AT-SPI bus")

    if a.cmd == "dump":
        acc, path = resolve(app, a.sel)
        t = walk(acc, path, a.depth)
        if a.json:
            json.dump(t, sys.stdout, ensure_ascii=False, indent=1)
        else:
            print_tree(t)
    elif a.cmd in ("find", "focus"):
        crit = {k: v for k, v in (("role", a.role), ("name", a.name), ("id", a.id), ("state", a.state)) if v}
        if a.cmd == "focus":
            crit = {"state": "focused"}
        for n in flat(walk(app)):
            ok = (("role" not in crit or n["role"] == crit["role"]) and
                  ("name" not in crit or re.search(crit["name"], n["name"] or "")) and
                  ("id" not in crit or n["id"] == crit["id"]) and
                  ("state" not in crit or crit["state"] in n["states"]))
            if ok and n["path"]:
                print(line(n))
    elif a.cmd in ("act", "grab", "scroll"):
        acc, path = resolve(app, a.sel)
        print("target:", line(node_info(acc, path)))
        root, rpath = resolve(app, a.diff_root) if a.diff_root else (app, "")
        before = walk(root, rpath)
        rec = Recorder(a.app, a.quiet_children)
        if a.cmd == "act":
            act = acc.get_action_iface()
            if act is None:
                sys.exit("node has no Action interface")
            idx = 0
            if a.action is not None:
                names = [Atspi.Action.get_action_name(act, i) for i in range(act.get_n_actions())]
                idx = int(a.action) if a.action.isdigit() else names.index(a.action)
            print("do_action", idx, "->", act.do_action(idx))
        elif a.cmd == "grab":
            print("grab_focus ->", acc.get_component_iface().grab_focus())
        else:
            print("scroll_to ->", acc.get_component_iface().scroll_to(Atspi.ScrollType.ANYWHERE))
        print("events:")
        rec.run(a.watch)
        rec.close()
        report_duplicates(rec.events)
        print("tree changes:")
        diff(before, walk(root, rpath))
    elif a.cmd == "watch":
        rec = Recorder(a.app, a.quiet_children)
        rec.run(a.seconds)
        report_duplicates(rec.events)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
