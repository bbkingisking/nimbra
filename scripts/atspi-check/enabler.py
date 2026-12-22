#!/usr/bin/env python3
"""Stand in for a screen reader's presence: set org.a11y.Status.IsEnabled and stay on the
bus (at-spi-bus-launcher drops it back to false once the client that set it is gone).
Logs and undoes any flip to false."""
import os, sys, time
def private_session_only():
    """Refuse to run on any bus but the check's own: the real desktop is never touched."""
    run = os.environ.get("ATSPI_CHECK_RUN", "")
    if not run or os.environ.get("DBUS_SESSION_BUS_ADDRESS") != f"unix:path={run}/run/bus":
        sys.exit("refusing: run through scripts/atspi-check/check.sh (its private session only)")


private_session_only()
from gi.repository import Gio, GLib
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
def set_enabled():
    bus.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.freedesktop.DBus.Properties", "Set",
                  GLib.Variant("(ssv)", ("org.a11y.Status", "IsEnabled", GLib.Variant("b", True))),
                  None, 0, -1, None)
    print(time.strftime("%T"), "IsEnabled=true", flush=True)
def changed(conn, sender, path, iface, signal, params):
    _, props, _ = params.unpack()
    if props.get("IsEnabled") is False:
        print(time.strftime("%T"), "IsEnabled flipped to false; setting it again", flush=True)
        GLib.idle_add(lambda: (set_enabled(), False)[1])
bus.signal_subscribe("org.a11y.Bus", "org.freedesktop.DBus.Properties", "PropertiesChanged",
                     "/org/a11y/bus", None, 0, changed)
set_enabled()
GLib.MainLoop().run()
