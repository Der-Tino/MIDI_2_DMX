#!/usr/bin/env bash
# MIDI2DMX – macOS installer (.pkg) from target/bundled. Usage: installer/macos/build-pkg.sh <version> <out.pkg>
# Three parts: CLAP and VST3 (both chosen by default, either can be unticked under "Customize")
# and the licences (always). A package installs into /Library/Audio/Plug-Ins/…; files placed by
# the macOS Installer get no quarantine flag, so no `xattr` step is needed afterwards.
set -euo pipefail
VER="$1"; OUT="$2"
B=target/bundled
W=$(mktemp -d)
ID=io.github.der-tino.midi2dmx

# pkgbuild marks bundles "relocatable" by default: an older copy elsewhere would then be updated
# in place of the standard folder. Switch that off.
component() { # name root-dir
  local name="$1" root="$2"
  pkgbuild --analyze --root "$root" "$W/$name.plist" >/dev/null
  local i=0
  while /usr/libexec/PlistBuddy -c "Print :$i" "$W/$name.plist" >/dev/null 2>&1; do
    /usr/libexec/PlistBuddy -c "Delete :$i:BundleIsRelocatable" "$W/$name.plist" >/dev/null 2>&1 || true
    /usr/libexec/PlistBuddy -c "Add :$i:BundleIsRelocatable bool false" "$W/$name.plist"
    i=$((i + 1))
  done
  pkgbuild --root "$root" --component-plist "$W/$name.plist" --identifier "$ID.$name" \
    --version "$VER" --install-location / "$W/pkgs/$name.pkg"
}
mkdir -p "$W/pkgs"

mkdir -p "$W/clap/Library/Audio/Plug-Ins/CLAP" "$W/vst3/Library/Audio/Plug-Ins/VST3"
cp -R "$B/MIDI2DMX.clap" "$W/clap/Library/Audio/Plug-Ins/CLAP/"
cp -R "$B/MIDI2DMX.vst3" "$W/vst3/Library/Audio/Plug-Ins/VST3/"
component clap "$W/clap"
component vst3 "$W/vst3"

D="$W/docs/Library/Application Support/Der-Tino/MIDI2DMX"
mkdir -p "$D"
cp -R "$B/licenses" "$B/README.txt" "$D/"
pkgbuild --root "$W/docs" --identifier "$ID.docs" --version "$VER" --install-location / "$W/pkgs/docs.pkg"

mkdir -p "$W/res"
cp LICENSE "$W/res/LICENSE.txt"
cat > "$W/res/welcome.txt" <<TXT
MIDI2DMX $VER by Der-Tino

Installs the plugin for your DAW:
  CLAP → /Library/Audio/Plug-Ins/CLAP   (REAPER, Bitwig …)
  VST3 → /Library/Audio/Plug-Ins/VST3   (Cubase, Ableton Live, REAPER …)
Under "Customize" you can untick one of them. Your patches in Documents/Der-Tino/MIDI2DMX stay as they are.

Installiert das Plugin für deine DAW (CLAP und VST3, unter „Anpassen“ abwählbar).
Deine Patches in Dokumente/Der-Tino/MIDI2DMX bleiben unberührt.
TXT
cat > "$W/res/conclusion.txt" <<TXT
Done. Let your DAW rescan its plugins (REAPER: Settings → Plug-ins → Re-scan).
Network output: macOS asks once whether your DAW may use the local network – allow it, or Art-Net/sACN won't get out.

MIDI2DMX is free software under the GPLv3 – the licence files are in /Library/Application Support/Der-Tino/MIDI2DMX/licenses.

Fertig. In der DAW die Plugin-Liste neu einlesen.
Netzwerk-Ausgabe: macOS fragt einmal, ob die DAW das lokale Netzwerk nutzen darf – erlauben, sonst kommt kein Art-Net/sACN raus.
TXT

cat > "$W/dist.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>MIDI2DMX $VER</title>
  <welcome file="welcome.txt" mime-type="text/plain"/>
  <conclusion file="conclusion.txt" mime-type="text/plain"/>
  <options customize="allow" require-scripts="false" hostArchitectures="x86_64,arm64"/>
  <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
  <choices-outline>
    <line choice="clap"/>
    <line choice="vst3"/>
    <line choice="docs"/>
  </choices-outline>
  <choice id="clap" title="CLAP" description="Recommended for REAPER and Bitwig. /Library/Audio/Plug-Ins/CLAP">
    <pkg-ref id="$ID.clap"/>
  </choice>
  <choice id="vst3" title="VST3" description="For Cubase, Ableton Live, Studio One, REAPER. /Library/Audio/Plug-Ins/VST3">
    <pkg-ref id="$ID.vst3"/>
  </choice>
  <choice id="docs" title="Licences" visible="false" enabled="false" selected="true">
    <pkg-ref id="$ID.docs"/>
  </choice>
  <pkg-ref id="$ID.clap" version="$VER" onConclusion="none">clap.pkg</pkg-ref>
  <pkg-ref id="$ID.vst3" version="$VER" onConclusion="none">vst3.pkg</pkg-ref>
  <pkg-ref id="$ID.docs" version="$VER" onConclusion="none">docs.pkg</pkg-ref>
</installer-gui-script>
XML

productbuild --distribution "$W/dist.xml" --resources "$W/res" --package-path "$W/pkgs" "$OUT"
rm -rf "$W"
echo "built $OUT"
