# Changelog

Only what changed for users – beta-to-beta back-and-forth is left out.

## 1.4.0 (in progress)

- **Safer on foreign networks:** the node search lists each node's universes and marks which ones
  get our signal; with broadcast and several nodes on our universes a hint suggests unicast to
  your node. A warning next to the target IP explains broadcast.
- **COM ports:** ports without an FTDI chip are marked ⚠ with a warning – a wrong port sends DMX
  to another device.
- README: what the plugin does and doesn't do on your computer, and the network/COM port caveats.
- **Automation slots (rc.4):** up to 256 plugin parameters the DAW can automate (default 32) –
  in any DAW, in REAPER also with parameter modulation. Each slot drives a group, a device
  (brightness) or one channel; it acts once it moves, the latest change wins against notes. Set
  up under Inputs; names show in the DAW after reloading the plugin.
- **Group / device dimmer (rc.5):** automation slots on a group or device scale the brightness
  like a DCA – the notes keep running underneath. Quick keys for the slot count (off, 8 … 256,
  always a multiple of 8). In REAPER "Save & restart plugin" applies a new count and names
  without taking the plugin offline by hand.
- **Master dimmer by automation (rc.5):** Inputs → "Control the master dimmer from the DAW"
  switches on the DAW parameter "Master" (off by default – switch it on if your project automates
  the master). Automation slots are Expert now; fresh installs start without slots.
- **Simple mode, tidier (rc.6):** Simple turns routing, tempo, external input and audio trigger
  instances off (set up and used in Expert); only universe 0 is sent in a fresh setup, universe 1 is
  prepared but off; universes that aren't sent show grey in the MIDI mapping. Save block always at
  the top with an outline; Inputs and Settings each mark their own unsaved changes; drop-down
  arrows always point down; "pkt/s" in the header; About shows just the version.
- **Troubleshooting explains MIDI routing (rc.6):** how MIDI gets into the plugin, notes on an
  unmapped channel, a universe that isn't sent.
- **Aftertouch help (rc.6):** "?" next to the switch – how to draw poly aftertouch in REAPER,
  Cubase, Bitwig, Studio One, and what to do in DAWs without it (master dimmer / automation slots).
- **Installers (rc.6):** no licence page to accept (Windows and macOS) (GPLv3 needs no consent to use it –
  the licence is in the install folder), own images instead of the default box, language picked
  from the system.
- **Fewer riddles (rc.5):** Live shows when an automation dimmer holds light down ("Dimmed by
  automation: 3: Verse 40 %"); troubleshooting checks automation dimmers and a master the DAW moves
  while "from the DAW" is off. Simple mode says when automation slots are set up and acting.
  Unsaved changes show at the top of Inputs too; routing says when only tempo rows act; slots show
  "– waiting" until the DAW moves them.
- **Note cheat sheet (rc.4):** Patch → "Note cheat sheet …" lists which note drives which channel
  of every device, plus routing and automation slots – to copy or as a PDF.
- **For beginners:** setup assistant (where the light goes, which lamps, which note), Simple /
  Expert mode, a "No light?" check that walks the whole chain, *Learn notes* in the patch, "?"
  with a *Terms* list. Tabs: Live · Patch · Fixtures (My Fixtures / Fixture Library) · Inputs ·
  Settings; the network monitor opens via *Check network*.
- **Inputs reworked (rc.3):** roles *Main Instance* / *Audio Trigger Instance* (the rest of a
  trigger instance is greyed out, the header reduced); *Allow external input* switch; **routing**
  source → target with Momentary / One-Shot / Latch and strength; audio trigger with two draggable
  thresholds (hysteresis) and hold-off; trigger instances say hello once a second with a hidden ID
  and show up by themselves (grey / yellow when gone / bypassed); tempo pulses as a source; local
  trigger port (127.0.0.1) separate from the OSC input device; only routed sources act; the patch
  shows "← Kick" on driven groups.
- **New tab "Inputs":** everything besides the MIDI track in one place.
  - **Trigger instances:** one main instance holds the patch and sends; further instances on other
    tracks (kick, snare, vocals) only hand their hits and their track's MIDI over (OSC on
    127.0.0.1). The user picks the role per instance; two main instances get a warning.
  - **Audio trigger:** hits in the track's audio become notes (threshold, hold-off, note length,
    velocity by loudness).
  - **Strobe on tempo:** strobe channels flash at DAW tempo × ¼ … 8 (triplets too) while their
    note is held; fixed tempo and tap as an alternative.
  - **MIDI devices** opened directly, **OSC input** (`/midi2dmx/note`, master, blackout,
    `/<universe>/dmx/<channel>`), **DMX input** from Art-Net/sACN/OSC with HTP, input wins or
    pass-through.
  - The MIDI channel → universe mapping and aftertouch moved here from Settings.
- **Network outputs:** *changes only* (keep-alive once a second, for WLAN nodes) per output, and
  sACN *claim only patched channels* (per-channel priority).
- **Installers:** `MIDI2DMX-windows-setup.exe` (CLAP/VST3 to choose, VST3 folder with the plugin
  icon, uninstaller) and `MIDI2DMX-macos.pkg` (into /Library/Audio/Plug-Ins, no xattr step). The
  Linux ZIP has an `install.sh`. Not signed yet – the first start asks once. The ZIPs stay as the
  portable version.
- **Override / lock status** in the header and the folded bar: a yellow lamp with "Override active
  (n ch)"; a LOCK (holds even against MIDI) makes it blink slowly. Click goes to Live, the reset keys
  sit right next to it.
- **Header like a rack unit:** a label column (MASTER, OUT, PATCH), Blackout and Output as keys that
  light up red/green, the active universes as small plaques, the last MIDI event in a little window.
- Network monitor: *Mark overlaps* is on from the start.
- Small fixes: MIDI channel table rows aligned with small × keys, wider range labels and effect
  drop-downs in the fixture editor, ▸ arrows no longer cut off, scroll bars beside the content
  instead of over it, custom notes table without monospace.

## 1.3.0 (2026-12-28)

News-DE: MIDI2DMX 1.3.0 ist da: neuer Name, neuer Look und ein Netzwerk-Monitor, der Art-Net und sACN zeigt und Überschneidungen rot markiert.
News-EN: MIDI2DMX 1.3.0 is out: new name, new look and a network monitor that shows Art-Net and sACN and flags overlaps in red.

### New name and look
- **MIDI2DMX by Der-Tino** is the new name of MIDI ArtNet Bridge / DMX Bridge: the plugin speaks
  far more than Art-Net by now, and Art-Net is someone else's name. In the host it shows as
  „MIDI2DMX (Der-Tino)“, the files are `MIDI2DMX.clap` / `MIDI2DMX.vst3`. The plugin IDs stay the
  same, so REAPER projects keep loading it. **Delete the old `DMX Bridge.clap` / `.vst3`** – the
  same plugin twice confuses the host.
- **Network monitor** (was Art-Net monitor): also listens for **sACN/E1.31** – with the sender's
  source name and priority – and shows the protocol of every sender. Several senders on one
  universe: red with the shared channels, yellow when they don't overlap; *Mark overlaps* paints them
  red in the view. The output table says where each universe goes (broadcast, fixed IP, multicast,
  USB). Our own packets coming back over loopback no longer show up as a second sender.
- **Fades with poly aftertouch instead of CC lanes:** hold one note and draw its curve in the
  *Poly Aftertouch* lane – works on every slot and moves with the note. MIDI CCs no longer set
  values (only All Notes Off on stop counts). New switch *Settings → Listen for aftertouch*.
- **Tidier download:** the plugins and a short `README.txt` at the top, every licence text in
  `licenses/`. No more empty leftover `DMX Bridge.vst3` from the build cache.
- **Config folder** is now `Documents/Der-Tino/MIDI2DMX` (room for more Tino plugins). The old
  `Documents/DMX-Bridge` is moved there once, with everything in it, the first time the plugin starts.
- **New logo:** a 5-pin MIDI socket whose contacts flash with incoming MIDI, next to the
  wordmark „MIDI₂DMX“ – a picture file (`assets/midi2dmx.png`), sharp at every UI size.
- **Fixture library** updated to QLC+ 4148033 (2026-12-23), with our fix for the *ADB Warp M*
  (external DMX output channel names) that QLC+ accepted.
- **Tinotronix emblem** on the scope is a picture file too (`assets/tinotronix.png`); replace the
  file to change it.
- **One look, 2000s style:** every button is a glossy key, the tabs are big keys that are easy to
  hit, the master fader has a glowing run and a chrome cap, *View* is a List/Stage switch, the
  header folds away with a handle in the middle. Groups are framed – heading and rows sit inside
  one outline with an orange bar. The Art-Net monitor grid is an amber LCD panel.
- *(rc.1/rc.2 only)* **Skins** (*Settings → Display → Skin*) – dropped again in rc.3:
  - **Rack '02** (new default): faceplate like the rack plugins of the early 2000s – steel
    plate, screws, 70s stripes, amber LCD readouts, lit keys, fader caps like on a desk; group
    headings as warm bands, universe and address as small LCD windows, lighter every second line.
  - **Classic**: the plain dark look of 1.2.
  Skins only change colours and edges; sizes, layout and what colours mean stay the same.

## 1.2.0 (2026-12-22)

### Built for the stage
- Saving during a show no longer drops the light: a reload keeps every channel whose assignment
  didn't change – value, override, lock and group levels.
- If the config folder or patch can't be read for a moment (USB stick, network/cloud folder),
  the last show keeps running; the header says so in red.
- Should the sending ever crash, it restarts itself at once (shown in the header).
- Removing the plugin no longer waits long for an update check on an offline laptop.
- **Bypass in the host stops the output** – the plugin has a real bypass now: the light goes to
  black for a moment, then nothing is sent; before, it kept sending the last state while bypassed.
- Output / Blackout / Master act at once, even after the plugin sat idle for a long time (the
  Output switch could no longer be switched back on).
- Art-Net Monitor: input (from the network) and output (this instance) side by side, each
  foldable; plain universe numbers, and a hint with the usual causes when nothing arrives from
  the network.
- The master lights up yellow when it isn't at 100 % and red at 0 %; the Blackout switch is red
  while on – a dimmed or dark show can't go unnoticed.
- **A patch carries copies of its own fixtures.** A deleted fixture or a patch handed to someone
  else keeps working; *Add to “My Fixtures”* turns the copy into a file again.

### First start and usability round
- **Example patch on first start:** 2 RGB PARs (group *Stage Front*) and an RGBW wash
  (*Stage Rear*), so faders, stage view, groups and MIDI notes are visible right away. A card in
  *Live* says what it is and how to replace it.
- **Stage view:** the preview in *Live* has a *View* menu – *Stage* puts every group at its place
  (front / middle / rear × left / centre / right, chosen at the group heading in *Patch*), *List*
  shows all devices side by side as before.
- **Help box in Settings:** how MIDI becomes light (one note = one DMX channel, 128 notes = one
  block, 4 blocks = one universe), the limits (16 MIDI channels = at most 4 full universes,
  velocity steps of 2, sACN counts from 1), the colours and the terms. Settings start with the
  outputs, then the MIDI mapping.
- **Status at a glance:** one output pill in the header (✔ green sending · ⚠ yellow check it ·
  ✖ red not getting out; details on hover, click = settings) and a MIDI lamp that flashes with
  every incoming message. States carry a sign as well as a colour.
- **Tables:** calmer blue-grey heading with a clear edge, visible lines, an opened device sits in
  a frame; narrower columns and short labels (*Ch. mode*, *12 ch*, *Uni.*); the *Fixture*
  column is gone (change it in the ▸ part of the line); one channel shows *53*, one note
  *note 52*; *Active range* only for channels that really have ranges; custom notes with separate
  *MIDI channel* and *MIDI note* columns.
- **Fewer slips:** Ctrl+S saves the patch or the fixture, Esc closes windows; click the ⚠ of an
  overlapping line to move it to the next free address; a missing fixture says so in the line
  and the ▸ part offers another one; **unsaved patch changes survive closing the plugin or
  REAPER** (kept in `drafts/`, back on next open).
- **Group manager** (*Patch → Groups …*): create, rename, sort and delete groups and set their
  stage place; every patch line has a *Group* dropdown (with *+ New group …*). The fixture picker
  in the ▸ part is gone – it only appears when a line's fixture is missing. A new group is named
  after the first free stage place (*Front centre* …) and follows its place until you rename it.
- **Art-Net Monitor:** input and output tables sit next to each other without a gap; opens with the plain view; the phosphor scope (Tinotronix) is an option in
  *Settings → Display*.
- Brighter hint text and slightly larger small text – readable on a dark stage.

### Easier
- **Patch:** the patch file in one line (*Save* turns yellow when there are changes; the rest sits
  behind *⋯*); one *+ Add device* window with search (*My Fixtures · Fixture Library*); every
  line shows its MIDI notes; clear column names; overlapping addresses in red naming the other
  device; *Edit* on every line opens its fixture (a template or library fixture becomes your own
  copy); *Undo* after *Remove* (also Ctrl+Z).
- **Custom MIDI notes:** in an expanded device line, *Custom notes* lets you give single channels
  any MIDI channel and note; custom notes are yellow everywhere.
- **Colours:** yellow means “changed / overridden”; plain information (DMX range, MIDI notes) is
  blue.
- **Groups for sorting:** give patch lines a group (*Stage Left*, *Stage Right*, *Blinder*,
  *Ambience* …); patch, Live and the stage view are ordered by it, the stage shows the groups
  side by side. The old groups (one note on a group channel) are gone – custom MIDI notes cover
  that; old group lines in a patch are ignored with a note.
- **Same columns in Patch and Live:** name (your own or the model), maker (*My Fixtures* and
  templates in italic blue – not a company), channel mode, universe, DMX, MIDI.
- **MIDI mapping** (*Settings*) is a list now: only the channels in use, *+ Add mapping* for more.
- **More outputs (as in QLC+):** E1.31 / sACN (multicast or unicast), OSC (`/<universe>/dmx/<channel>`,
  like QLC+) and OLA; Eurolite USB-DMX512 PRO (old version) and DMX4ALL USB-DMX; Pro-compatible
  adapters (DMXking ultraDMX, Eurolite PRO MK2) named in the list; sACN priority and Open DMX frame
  rate adjustable. The QLC+ import takes these outputs over too.
- **Templates:** more of them (RGB PAR, LED bar, blinder, strobe, fog machine, hazer); they are
  starting points in *My Fixtures*, no longer devices of their own.
- **Address plan:** *Save as PDF* (into export/, no print dialog) next to *Print*.
- **My Fixtures:** ranges explain themselves (*Custom label* instead of *Text*); no switching away
  from a fixture with unsaved changes.
- **Live:** device lines and faders as a table with column headings; values as DEC, % or HEX;
  the type column only where it adds something.
- **Quick start** on the Live tab until devices and MIDI are set up; the active patch is always
  shown at the top; *Custom Fixtures* is now *My Fixtures*; more help texts in help mode.

### New
- **USB DMX adapters** next to Art-Net: Enttec DMX USB Pro and compatibles, Open DMX (FTDI),
  uDMX. Output chosen per universe (*Settings → Outputs*: Art-Net / USB / off). An Enttec Pro
  is asked for its firmware, so “connected” means it really answered; ports are listed as
  FTDI / USB / not USB.
- **Outputs at a glance:** the top of the window shows every output with its universes,
  adapter, port and state (green answered, yellow unconfirmed, red not connected).
- **QLC+ import:** take over a QLC+ workspace – patch, own fixtures and output settings.
- **Groups:** one note drives several channels at once (e.g. all dimmers), played on their own
  MIDI channel (default CH 16, *Settings*).
- **Address plan** (*Patch*): what to set on every fixture – start address and DIP switches
  side by side; copy as text or print on A4.
- **Fixture test** (*Live → Fader → Test*): test buttons per device and for all devices, held
  or latched (*Test hold*); per channel you tick what goes to 255. Overrides MIDI, master and
  blackout; the fader area glows red while testing.
- **Test values:** in test mode a fader, *0* or *Max* sets a test-only value (red) – it holds
  while testing and vanishes when test mode ends; normal overrides underneath stay as they were.
  Faders show their state: yellow = override or locked, red = test value.
- **Fader overrides:** a moved fader wins until MIDI arrives on that channel; a lock keeps it
  against MIDI; *Reset faders* / *Reset faders + locks*. The fader area glows yellow while
  overrides are active.
- **Art-Net Monitor** (new tab): every Art-Net sender on the network per universe, two senders
  on one universe flagged in red, plus this bridge's own output (also unicast / USB). All 512
  channels with *Memory* (channels that were ever on). Shown as a vintage oscilloscope by
  default – INTENSITY, FOCUS, SCALE ILLUM, POWER, SOURCE and CHANNEL knobs; plain grid in
  *Settings*. DISPLAY buttons: values as DEC, % or HEX, or TRACE – all 512 channels drawn as
  one beam curve with afterglow and a cursor on the selected channel. In TRACE, CH / DIV zooms
  (512 down to 16 channels across the screen) and POSITION picks the block.
- **Update check** on startup (*Settings → About*, can be switched off), optionally including betas.
- **REAPER:** the CLAP version switches “Prevent anticipative FX” on for its track by itself.

### Changed
- Patch: a device line opens (▸) to show every channel with its MIDI note per device; the DMX
  column shows the start address in yellow. Consistent wording: Uni., Add., Amount, CH n.
- Live tab takes the colour of the fader area (red = test, yellow = overrides).
- Patch: *Save* / *Discard* sit in the Patches row; greyed-out buttons say why on hover.
- Patch: devices are added from the *Devices* heading – *+ Custom device …* (searchable) or
  *+ From the Fixture Library …* (the library in a window); the address plan opens in its own
  window; groups moved to the bottom. The Custom Fixtures picker can be searched.
- **Own file formats:** patches are `.dmxpatch`, own fixtures `.fixture` (old `.txt` files are
  renamed once on start). QLC+ projects are only ever imported into a new patch, never written.
- **Templates:** the shipped generic fixtures are built-in templates now – *From template …*
  makes an own copy; unchanged copies from older versions are removed (patches keep working).
- **Own fixtures:** can always be deleted, sorted into folders (e.g. per band), exported as a
  QLC+ `.qxf`; *Expand all ranges* sits in the Channels heading.
- **Patch:** each device of a line can get its own name (e.g. Stage Left) and its own start address.
- The header folds away (▲ top right) to one line with the tabs and the packets/s indicator.
- Art-Net Monitor: *Run in background* keeps listening and remembering (MEMORY) while the
  monitor is not shown; off by default, then it costs nothing.
- Help mode (**?** top right): hovering sections and controls explains them; the grey hint lines
  only show while it is on.
- Art-Net Monitor: explanations behind a *?* in the heading; the row shown in the scope is
  always marked; this bridge's rows show their send rate.

### Fixed
- QLC+ project (.qxw) import said “no <Engine>” for real QLC+ files.
- REAPER crashed when the plugin was removed after the monitor had been open.
- Move-down button in the device list; rounded corners on selected tabs; glyphs the font lacks.

### Removed
- “Shared channels” per patch line (use groups instead). `gemeinsam=` / `shared=` in old patch
  files is still read and ignored.

## 1.1.0
- Named patches with a file manager; generic templates installed automatically.
- Library fixtures usable straight from the library (*Add to patch*, *Copy to custom fixtures*).
- Delete custom fixtures; *Add device* lets you choose the fixture; minimum window size.

## 1.0.0
- First stable release: MIDI notes → DMX over Art-Net, fixture library from QLC+, live view.
