#!/usr/bin/env bash
# MIDI2DMX – install on Linux. Copies the plugins into the plugin folders your DAW scans.
#
#   ./install.sh                     only for you: ~/.clap and ~/.vst3 (no sudo needed)
#   sudo ./install.sh --system       for all users: /usr/lib/clap and /usr/lib/vst3
#   ./install.sh --uninstall         remove again (add --system for the system folders)
#   ./install.sh --clap / --vst3     only one of the two formats
#
# Your patches in ~/Documents/Der-Tino/MIDI2DMX are never touched.
set -euo pipefail
cd "$(dirname "$0")"

CLAP_DIR="$HOME/.clap"; VST3_DIR="$HOME/.vst3"
MODE=install; WANT_CLAP=1; WANT_VST3=1
for a in "$@"; do
  case "$a" in
    --system) CLAP_DIR=/usr/lib/clap; VST3_DIR=/usr/lib/vst3 ;;
    --uninstall) MODE=uninstall ;;
    --clap) WANT_VST3=0 ;;
    --vst3) WANT_CLAP=0 ;;
    -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "Unbekannte Option / unknown option: $a (see --help)"; exit 1 ;;
  esac
done

if [ "$MODE" = uninstall ]; then
  [ "$WANT_CLAP" = 1 ] && rm -rf "$CLAP_DIR/MIDI2DMX.clap"
  [ "$WANT_VST3" = 1 ] && rm -rf "$VST3_DIR/MIDI2DMX.vst3"
  echo "MIDI2DMX entfernt / removed."
  exit 0
fi

if [ "$WANT_CLAP" = 1 ] && [ -e MIDI2DMX.clap ]; then
  mkdir -p "$CLAP_DIR"; rm -rf "$CLAP_DIR/MIDI2DMX.clap"; cp -R MIDI2DMX.clap "$CLAP_DIR/"
  echo "CLAP → $CLAP_DIR/MIDI2DMX.clap"
fi
if [ "$WANT_VST3" = 1 ] && [ -e MIDI2DMX.vst3 ]; then
  mkdir -p "$VST3_DIR"; rm -rf "$VST3_DIR/MIDI2DMX.vst3"; cp -R MIDI2DMX.vst3 "$VST3_DIR/"
  echo "VST3 → $VST3_DIR/MIDI2DMX.vst3"
fi
echo
echo "Fertig. DAW-Plugin-Liste neu einlesen. / Done. Let your DAW rescan its plugins."
# USB-DMX adapters show up as /dev/ttyUSB* – only members of the dialout group may open them
if command -v id >/dev/null && ! id -nG "${SUDO_USER:-$USER}" 2>/dev/null | grep -qw dialout; then
  echo
  echo "USB-DMX (Enttec, FTDI): dein Benutzer ist nicht in der Gruppe 'dialout'. Einmalig:"
  echo "USB DMX (Enttec, FTDI): your user is not in the 'dialout' group. Once:"
  echo "  sudo usermod -aG dialout ${SUDO_USER:-$USER}   # dann ab- und anmelden / then log out and in"
fi
