# atspi-check

Reads Nimbra's accessibility tree through the real Linux stack, AT-SPI, as Orca gets it:
roles, names, states, attributes, actions, values, text and caret, and the events a screen
reader hears. The unit tests (`src/a11y_tests.rs`) check what Nimbra hands to AccessKit;
this checks what comes out of AccessKit's Linux adapter, which drops or reshapes some of it.

## It never touches your desktop

Everything runs in a private, headless session in its own folder
(`ATSPI_CHECK_RUN`, by default `~/.cache/nimbra-atspi-check`):

- its own `HOME` and every XDG folder, including `XDG_RUNTIME_DIR`;
- its own D-Bus session (`dbus-daemon`), AT-SPI bus (`at-spi-bus-launcher`) and registry;
- a headless sway (`WLR_BACKENDS=headless`) with its own Wayland socket, so keys and
  screenshots only ever reach it;
- the demo build (`NIMBRA_DEMO=1`), run from its build folder, never installed.

Each part is a systemd user unit (`nimbra-atspi-check-*`), stopped by unit. `probe.py`,
`enabler.py` and `check.sh keys` refuse to run on any bus or display but the check's own.

## What it needs

sway, wtype, grim, dbus-daemon, at-spi2-core (`/usr/lib/at-spi-bus-launcher`,
`/usr/lib/at-spi2-registryd`), and Python 3 with PyGObject and `Atspi-2.0`. Orca is not
needed. Linux only.

## Use

```bash
cargo build
scripts/atspi-check/check.sh start
scripts/atspi-check/check.sh app
scripts/atspi-check/check.sh probe dump --wait 20          # the whole tree
scripts/atspi-check/check.sh probe find --role "push button"
scripts/atspi-check/check.sh probe act id:settings --quiet-children   # press, see events
scripts/atspi-check/check.sh probe grab "role:entry/name:^To$"       # focus a field
scripts/atspi-check/check.sh keys hello                     # type in the private session
scripts/atspi-check/check.sh probe watch --seconds 5 --quiet-children
scripts/atspi-check/check.sh shot /tmp/shot.png
scripts/atspi-check/check.sh stop
```

A node is picked by its path of child indices (`0/0/2/1`), `id:<accessibility id>`,
`name:<regex>` or `role:<AT-SPI role>/name:<regex>`. `act` runs an action (the first, or
one by name such as `show-context-menu`), prints the events it caused (repeated focus
changes or announcements are flagged as duplicates) and the tree's changes.
`NIMBRA_BIN` runs another build; `CARGO_TARGET_DIR` is honoured.

## Good to know

- at-spi-bus-launcher sets `IsEnabled` back to false a few seconds after the client that set
  it leaves; `enabler.py` stays on the bus as a screen reader would, or AccessKit turns off.
- A headless seat has no keyboard, so no window is ever active: the session keeps an idle
  virtual keyboard (`wtype -s`) that types nothing.
- Windows float, so a second window (Settings) doesn't squeeze the main one into its
  narrow layout.
- libatspi prints "AddAccessible with unknown signature" for AccessKit's cache: harmless.
