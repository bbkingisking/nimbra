#!/usr/bin/env bash
# Runs Nimbra's demo build in a private, headless session with its own AT-SPI bus, and reads
# its accessibility tree there the way Orca does. Nothing reaches the real desktop: its own
# HOME and XDG folders, D-Bus session, AT-SPI bus and headless sway, started as systemd user
# units and stopped by unit. See README.md.
#
#   scripts/atspi-check/check.sh start           the session (D-Bus, AT-SPI, sway, a keyboard)
#   scripts/atspi-check/check.sh app [args]      the demo app in it (NIMBRA_DEMO=1)
#   scripts/atspi-check/check.sh probe <cmd>     probe.py in it (dump, find, act, watch...)
#   scripts/atspi-check/check.sh keys <wtype>    keys to the private compositor only
#   scripts/atspi-check/check.sh shot [file]     a screenshot of it
#   scripts/atspi-check/check.sh stop            stop it all
#   scripts/atspi-check/check.sh status
#
# ATSPI_CHECK_RUN     the run folder (default ~/.cache/nimbra-atspi-check)
# ATSPI_CHECK_UNIT    the units' prefix (default nimbra-atspi-check)
# NIMBRA_BIN          the build to run (default $CARGO_TARGET_DIR or target, /debug/nimbra)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
run="${ATSPI_CHECK_RUN:-${XDG_CACHE_HOME:-$HOME/.cache}/nimbra-atspi-check}"
unit="${ATSPI_CHECK_UNIT:-nimbra-atspi-check}"
bin="${NIMBRA_BIN:-${CARGO_TARGET_DIR:-$repo/target}/debug/nimbra}"
units=(app kbd session)

# The private session's environment. Only ever this: never the desktop's bus or display.
private_env() {
  export ATSPI_CHECK_RUN="$run"
  export HOME="$run/home" XDG_CONFIG_HOME="$run/config" XDG_DATA_HOME="$run/data" \
    XDG_CACHE_HOME="$run/cache" XDG_STATE_HOME="$run/state" XDG_RUNTIME_DIR="$run/run"
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$run/run/bus" SWAYSOCK="$run/run/sway-ipc.sock"
  export GIO_USE_VFS=local GVFS_DISABLE_FUSE=1 NIMBRA_DEMO=1
  unset DISPLAY AT_SPI_BUS_ADDRESS XMODIFIERS GTK_IM_MODULE QT_IM_MODULE WAYLAND_DISPLAY
  # The compositor picks its socket's name (wayland-0, wayland-1...): the one in our folder.
  local socket
  socket=$(cd "$run/run" 2>/dev/null && compgen -G 'wayland-[0-9]' | head -n1 || true)
  [ -n "$socket" ] && export WAYLAND_DISPLAY="$run/run/$socket"
  return 0
}

# Only the private compositor: refuse if the display is not our own socket.
own_display() {
  case "${WAYLAND_DISPLAY:-}" in
    "$run"/run/wayland-*) [ -S "$WAYLAND_DISPLAY" ] ;;
    *) echo "atspi-check: no private compositor running (check.sh start)" >&2; return 1 ;;
  esac
}

case "${1:-}" in
  start)
    systemd-run --user -q --unit="$unit-session" -p KillMode=control-group \
      -E ATSPI_CHECK_RUN="$run" "$here/check.sh" _session
    for _ in $(seq 100); do
      compgen -G "$run/run/wayland-[0-9]" >/dev/null && break
      sleep 0.1
    done
    # An idle virtual keyboard: a seat with no keyboard never makes a window active.
    systemd-run --user -q --unit="$unit-kbd" -E ATSPI_CHECK_RUN="$run" \
      "$here/check.sh" _keyboard
    echo "atspi-check: session in $run" ;;
  _session)
    private_env
    mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_STATE_HOME" \
      "$XDG_RUNTIME_DIR"
    chmod 700 "$XDG_RUNTIME_DIR"
    rm -f "$run/run/bus" "$run"/run/wayland-* "$SWAYSOCK"
    printf 'output HEADLESS-1 resolution 1400x900 scale 1\ndefault_border none\n%s\n' \
      'for_window [app_id=".*"] floating enable' > "$run/sway.conf"
    dbus-daemon --config-file=/usr/share/dbus-1/session.conf \
      --address="$DBUS_SESSION_BUS_ADDRESS" --nofork --nopidfile > "$run/dbus.log" 2>&1 &
    for _ in $(seq 50); do [ -S "$run/run/bus" ] && break; sleep 0.1; done
    /usr/lib/at-spi-bus-launcher --launch-immediately > "$run/atspi.log" 2>&1 &
    for _ in $(seq 50); do
      busctl --address="$DBUS_SESSION_BUS_ADDRESS" status org.a11y.Bus >/dev/null 2>&1 && break
      sleep 0.1
    done
    # The AT-SPI bus is dbus-broker, which asks systemd to start the registry: no systemd
    # on this bus, so it starts here.
    /usr/lib/at-spi2-registryd > "$run/registryd.log" 2>&1 &
    # A screen reader's presence: IsEnabled, held by a client that stays.
    python3 "$here/enabler.py" > "$run/enabler.log" 2>&1 &
    WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
      sway -c "$run/sway.conf" > "$run/sway.log" 2>&1 &
    wait $! ;;
  _keyboard)
    private_env
    own_display
    exec wtype -s 86400000 ;;
  app)
    shift
    [ -x "$bin" ] || { echo "atspi-check: no build at $bin (cargo build)" >&2; exit 1; }
    systemd-run --user -q --unit="$unit-app" -p KillMode=control-group -E RUST_BACKTRACE=1 \
      -E ATSPI_CHECK_RUN="$run" -p StandardOutput="file:$run/nimbra.log" \
      -p StandardError="file:$run/nimbra.log" "$here/check.sh" _app "$bin" "$@" ;;
  _app)
    shift
    private_env
    own_display
    exec "$@" ;;
  probe)
    shift
    private_env
    exec python3 "$here/probe.py" "$@" ;;
  keys)
    shift
    private_env
    own_display
    wtype "$@" ;;
  shot)
    private_env
    own_display
    grim "${2:-$run/shot.png}" ;;
  stop)
    for u in "${units[@]}"; do systemctl --user stop "$unit-$u" 2>/dev/null || true; done
    systemctl --user reset-failed "$unit-*" 2>/dev/null || true ;;
  status)
    systemctl --user list-units "$unit-*" --all --no-legend ;;
  *)
    sed -n '2,18p' "$0"
    exit 2 ;;
esac
