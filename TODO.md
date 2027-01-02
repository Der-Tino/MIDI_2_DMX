# TODO / Roadmap

## Done

- [x] **Resize grip (FabFilter style)** in the bottom-right corner: drag to resize, the zoom
      level stays; double-click or *Settings → Display → Default size* to reset. The window
      size is stored in `ui.txt` (in layout points, so it keeps its shape at every zoom level).
- [x] **Host-driven resize**: drag the edge of Reaper's FX window – the plugin follows, so it
      never has to extend past the bottom of the screen. Implemented in the vendored copy of
      NIH-plug (CLAP: `gui.can_resize/get_resize_hints/adjust_size/set_size`,
      VST3: `canResize/onSize/checkSizeConstraint`), see `vendor/nih_plug/VENDORED.md`.
- [x] **Language from the system locale** on first start (German systems → German,
      everything else → English); switchable at any time.

## Next

- [x] **Live table polish (seen in rc.4):**
  - header columns sit ~8 px right of the row columns (the space for ▸ in the header is wider
    than the real icon); the ▸ sits higher than the row text
  - singular/plural: “1 channels” → “1 channel”; a single address “53–53” → “53”; one note
    “notes 52–52” → “note 52” (Live and Patch)
  - old group line in a patch: say that saving the patch removes it (“… – saving the patch removes
    the line”)
  - “Info below tiles: nothing” → capital (“Nothing”), same wording as in Settings
- [x] **Patch table: drop the Fixture column** (redundant next to Name + Maker). Changing the
  fixture of a line moves into the ▸ expansion (combo there); Name, Maker, Channel mode … stay.
- [x] **Patch (and Live) columns narrower, shorter labels:**
  - “Channel mode” → “Ch. mode”; cell “12 channels” → “12 ch”
  - “Universe” → “Uni.”
  - all columns clearly narrower – lots of width for little information
  - Qty.: the number field only as wide as the heading “Qty.”
  - Start address: a bit narrower (keep the name)
  - MIDI cell stays “MIDI 1 · notes 0–11” (clear enough – revised)
  - heading “Order” above the ⏶⏷ arrows on the right
- [x] **Tables: clearer edges, less grey mush (Patch and Live):**
  - header row more clearly set off; not black – a calmer tinted dark (e.g. blue-grey)
  - an expanded device (e.g. the faders of Warp M in Live, the ▸ part in Patch) needs a visible
    frame/background, so you see where it starts and ends
  - focused text field in a table cell: its highlight is cut off at the cell edge (clip rect too
    tight – expand it horizontally too)
- [x] **QLC+ library check (rc.4, 1781 fixtures, `tools/check_library.py`):** structurally clean – no
  broken XML, no overlapping/gapped/out-of-range ranges, no modes with unknown channels. Found:
  - real copy-paste errors: ADB Warp M (ch. “…(Channel 3)” has range “…(Channel 1)”, channel names
    “Shutter D In/Out 3” and “…(Channe 2)”); Sagitter Prince “Reserved 3”
  - the same channel name twice with *different* content (a mode can't tell them apart; first one
    is used, as in QLC+): Shehds Big Bee Eyes 19x40W (Effect-R/G/B/W), Stairville Crown FX PAR77
    (Program mode), Stairville LED Par56 MKII RGBA and RGBW (Mode)
  - ~85 single ranges named a bit differently from their channel (e.g. Eurolite PIX-12 “Red Pixel
    1+2” → “Red 1”) – harmless, and hidden by the “active range only where ranges exist” rule
  - idea: report the real errors upstream to QLC+ (issue/PR), so they get fixed at the source
- [x] **Custom notes matrix:** split the heading into “MIDI channel” and “MIDI note” (two columns,
  there is room); the cells keep “MIDI 1” + note.
- [x] **Live “Active range” only where ranges exist:** a channel with a single 0–255 capability (most
  QLC+ channels) has no ranges – show “–” instead of repeating its name. Seen with ADB Warp M:
  its QLC+ definition has copy-paste names (channel 41 “…(Channel 3)” has the capability
  “…(Channel 1)”, channel 31 “Shutter D In/Out 3” → “Shutter D In/Out”) – library data, not our
  bug; with the rule above those disappear from the range column.

- [x] **Art-Net Monitor: gap between Input and Output (seen in rc.6):** the two columns take half
  the width each, so on a wide window there is a big empty space between the input table and the
  output table. Make the columns only as wide as their tables (input left, output right after it
  with a normal gap), or let the input table stretch its *Sender* column to fill.
- [x] **Group manager + group dropdown in the patch line (asked after rc.6):**
  - *Groups …* button in the patch toolbar opens a small manager: list of groups with name
    (rename), stage place, order (⏶⏷), device count, delete (devices go to “no group”),
    *+ New group*. Groups can exist empty (kept in the patch file, e.g. `@group Stage Front | stage=front`).
  - In every patch line a **Group** dropdown (own column, after Name): “–” + all groups +
    “New group …”. Replaces typing the name in the ▸ part.
  - Stage place then lives in the manager (heading in the table keeps a short label).
- [x] **Patch ▸ part: drop the Fixture dropdown (rc.6):** not needed – the fixture is chosen when
  adding a device, *Edit* opens it. Show a fixture picker only when the fixture is **missing**
  (red line “Fixture missing – choose another …”). Also: the first line of the ▸ frame is cut off
  at the top edge (frame top margin too small).
- [x] **Tinotronix as an option, not the default** (next release): the Art-Net Monitor opens with
  the plain view; the phosphor scope (Tinotronix) is switched on in *Settings* (e.g. “Phosphor
  display (Tinotronix)”), off by default.

- [x] **Check for updates** (*Settings → About*): ask the GitHub API
      (`/repos/Der-Tino/MIDI_2_DMX/releases`) at most once a day in a
      background thread, compare with `CARGO_PKG_VERSION` (semver incl. `-beta.N`), show
      “Version x.y.z available” with a link to the release page – never download or
      install anything by itself. Option to switch the check off (no network calls).
- [x] **Beta channel** (*Settings → About*: “Also offer beta versions”): off = only normal
      releases count, on = pre-releases too. Stored in `ui.txt` (`updates = off|stable|beta`). Done in 1.2.0-beta.2.
- [x] **Windows installer** (Inno Setup, built in CI next to the ZIP): choose CLAP and/or
      VST3, installs to `%COMMONPROGRAMFILES%\CLAP` / `\VST3` (admin) or the user folder,
      adds an uninstaller, leaves the config folder (`Documents\DMX-Bridge`) alone. The ZIP
      stays. Unsigned at first → SmartScreen warning; code signing costs money per year.
      **Upgrades must carry old installs over cleanly:**
      - remove plugin files from older versions / older names (e.g. a previous
        `DMX Bridge.clap` / `.vst3` in the other folder, or in the user folder when the new one
        goes system-wide) so Reaper does not list two copies;
      - migrate the config folder once, with a backup (`DMX-Bridge/backup-<version>/`) first:
        `oberflaeche.txt` → `ui.txt`, German keys → English keys, drop leftovers that no longer
        do anything (`address_view`, `gemeinsam=` / `shared=` in patch files), refresh the
        generic templates; a `version.txt` in the config folder says what was migrated;
      - the same migration also runs inside the plugin on first start (for ZIP users), the
        installer only triggers it early – one code path, no surprises.
- [x] **macOS installer** (`.pkg`) together with the next full release – without an Apple
      developer account ($99/year, notarization) Gatekeeper still warns.

## Art-Net Monitor scope (1.2.0)

- [x] Instrument front after the Tektronix 475: own TINOTRONIX emblem, alu frame, bezel,
      INTENSITY / FOCUS (sweet spot) / SCALE ILLUM (bulb-lit graticule, warm edge glow), POWER
      pull switch with pilot lamp, SOURCE section with LINK lamp, CHANNEL knob with CH / VALUE
      windows, mouse wheel on all knobs, grey knurled knobs with red pointers.
- [x] Phosphor look: afterglow, bloom, focus blur, edge defocus, weathered glass; MEMORY as
      glowing capsule dashes; Share Tech Mono as the screen font.
- [x] DISPLAY buttons DEC / % / HEX / TRACE; TRACE draws all channels as one beam curve,
      CH / DIV dial (clear skirt) zooms 512 → 16 channels, POSITION picks the block.
- [ ] Red trim in the CH / DIV knob has no job yet (idea: afterglow length).
- [x] POSITION knob: tan cap bigger and its inner (smooth) circle bigger too – too many ribs
      as it is now
- [x] Emblem: sine thinner and tighter (more periods), reaching even closer to the rim; the
      tube's top (bulb) a bit thicker and less round
- [x] CH / DIV: the red trim turns along with the knob (standing still looks odd while it has
      no job of its own)

## Custom fixtures, patch files, help – next round (from testing beta.29)

Custom Fixtures
- [x] "Discard" → "Discard changes"; every custom fixture can be deleted
- [x] Shipped generic fixtures become **templates**: not installed into fixtures/ any more,
      "Create fixture from template …" picks one and makes an own copy. Migration: unchanged
      generic files are removed and resolve as built-in types (patches keep working); changed
      ones stay as the user's own
- [x] "Expand all ranges" moves from the top bar into the Channels section
- [x] Folders for own fixtures (e.g. per band): sub-folders of fixtures/, grouped in every picker,
      "move to folder"
- [ ] Smoother layout of the fixture editor

Patch
- [x] Per-instance labels for devices with amount > 1 (e.g. Stage Left / Stage Right), each with
      its own address, kept in the patch
- [x] Patches section less cluttered; import (QLC+) visually separated below a rule
- [x] Own, unambiguous file format for patches (.dmxpatch / .fixture, done); a QLC+
      project is only ever imported into a new own patch, never written back

Help
- [ ] Help: hover tooltips like FabFilter's help hints (chosen) – coverage of all controls still growing

## rc.6 feedback (collected 2027-01-02)

Header
- [ ] Folded header: keep "pkt/s"; unfolded header: "packets/s" / "Pakete/s" written out.
- [ ] OUT block as wide as the MASTER block; the OUT field always as wide as its longest text.
- [ ] No "·" as separator in status texts – "Sending: 77 packets/s" (version line may keep it).
- [ ] Logo block: logo a bit bigger, "ART-NET · sACN · USB-DMX" under it, version on its own line
      below – one block about as high as the controls on the right, not wider than the logo.
- [ ] Top row: Simple/Expert and Size only in the unfolded header; folded: a small ⚙ menu with
      Size and Simple/Expert; "?" always visible. (Alternative discussed: Expert switch in Settings.)
- [ ] Default window size: everything is pushed down by the top row – check the layout.

Help
- [ ] "Terms" list: can't scroll, content cut off → its own small window like the fixture window
      (closable, scrollable); rename to "Glossary" / "Begriffe".

Updates
- [ ] Next to "Check for updates on startup" a checkbox "Tell me about betas" (RCs and betas).

Note cheat sheet
- [ ] Title "MIDI note cheat sheet"; a header row explaining the columns (device channel · MIDI
      channel · note); device heading with DMX start address; no "·" between everything.
- [ ] Window: every device in its own frame, clear columns (PDF works, same structure there).

## rc.6 test results (2027-01-02)

Bugs
- [ ] **Tempo doesn't pulse** (Tempo ×¼ → device, One-Shot 120 ms, DAW tempo 138): nothing while
      playing; one short flash when the transport stops. Check beat position from the host while
      playing, pulse index, one-shot off, and whether notes/All-Notes-Off from the track override it.
- [ ] **Symbols the fonts don't have** (font scan of all texts): 🥁 in front of trigger sources
      ("☐ pöng"), ①②③ in the troubleshooting text. Replace; keep the scan as a test.
- [ ] **Routing table:** the header (Source / Target / Mode / Strength) doesn't line up with the
      columns.
- [ ] **Automation slots without a target aren't saved** – keep added rows (reserved) even when
      empty.
- [ ] Packet rate jumped to ~300/s for a moment (Simple mode, routing present) – find out why.

Trigger instance
- [ ] Simple/Expert not switchable there (always Expert) + note "to change anything, go to the
      main instance".

Patch table
- [ ] Drag handle at the front of the row, the fold arrow smaller.
- [ ] Edit and Remove inside the table; Remove as a small ✕ / bin icon with hover text "Remove
      from patch".

Troubleshoot window
- [ ] Far too wide (wider than an ultrawide): wrap text, block/table layout, a sensible size with
      scroll bars; a visible close key, not only the ✕ in the corner.

Setup assistant / fresh start
- [ ] Assistant hard to find – a visible "Start assistant" key (Simple mode too), and an "Empty
      patch" to start fresh.

Header
- [ ] Override lamp breaks the folded header layout.
- [ ] Lock is missing in Simple mode – should be there.
- [ ] **Autosave** (on by default): saves every change; a switch in the unfolded header (or in the
      folded one instead of Simple/Expert) to try things without saving.

Test list (artifact): add a "doesn't work" state besides done.

Not tested yet (no hardware right now): MIDI devices, OSC/DMX input, external input switch, node
search, changes only, sACN per channel. Works: master dimmer automation, Windows installer, mouse
wheel (after reload), no double main instance seen again.

## Top priority: everything active is saved in the DAW project (asked 2027-01-02)

Moving a project to another computer must give the identical show. Plugin state is saved by every
DAW the same way (VST3 getState/setState, CLAP state extension – nih-plug `#[persist]`), so this
works in REAPER, Cubase, Live, Bitwig … alike; only when the project itself is saved.

- [ ] **Snapshot in the project:** config.txt, the active patch, the own fixtures it uses (and
      automation-slot / routing / input setup – all in config.txt) as one persisted field, updated
      on every save in the plugin. The folder stays as it is (in addition, not instead).
- [ ] **Version data:** revision counter, time, computer name, hash of the content and hash of the
      version it was based on (so we can tell which side changed).
- [ ] **Detection on load:** project snapshot vs. folder. Same → nothing. Different → a clear
      notice: "This project carries a different version of patch X than this computer (saved on
      <computer> at <time>)" with *Use the project's version* / *Keep this computer's* / *Decide
      later*. Which side changed follows from the base hash. Missing folder (new laptop) → the
      project's version is written into the folder.
- [ ] **Expert:** "Remove the saved show from this project".
- [ ] Later: **merge** (per device / per setting).

## rc.6 – CPU & stability for gigs (planned 2027-01-02)

Rule: when it gets tight, throttle the window first, then the send rate – never the audio part.

- [ ] **Load display** (Expert + troubleshooting): time per send loop, window frames per second,
      REAPER xruns if available. Then measure on the gig laptop: window open on Live vs closed.
- [ ] **Gig mode:** editing locked, window redraws rarely (5–10 fps) without animation or as a
      slim status view (output ok, MIDI arriving, master); node search, monitor etc. stay off.
- [ ] **Watchdog:** the plugin times its send loop and window; if it gets tight, the window draws
      less often, then the send rate drops (e.g. 40 → 20 fps), with a hint in the window.
- [ ] **REAPER xruns:** check whether the API exposes the underrun counter (GetUnderrunTime?);
      if so, react to dropouts: throttle the window at once and warn.
- [ ] **Sender wakes only when due** instead of every 2 ms.

### Watch
- [ ] **Mouse wheel stops scrolling** (rc.5, Windows/REAPER): clicking into the window doesn't help,
      closing and reopening the plugin window does. Seen after updating the plugin without
      re-adding it in REAPER – maybe focus / window state after the update. Watch whether it comes back.

### Installer
- [x] Windows: no click-through licence page (GPL note on the finished page), own header/side
      image instead of Inno's box, language from the system (dialog only if neither DE nor EN).
- [ ] **Plugin still loaded in a DAW** (seen in rc.6): Windows setup stops with "DeleteFile failed;
      code 5. Access is denied" on MIDI2DMX.clap – Inno's close-apps check didn't catch REAPER.
      Instead: check before copying whether the .clap/.vst3 is locked and say it plainly
      ("MIDI2DMX is still open in another program, e.g. REAPER – close it, then Try again"),
      in DE/EN. Same check for the macOS pkg if possible.
- [ ] **Code signing** (SmartScreen "Windows protected your PC"): apply at SignPath Foundation
      (free for open source) or similar; macOS notarisation (Apple Developer, 99 $/year).

## Priority (2026-12-30)

1. **rc.3 feedback** (comes next)
2. **Automation slots** – built (rc.4): count in Inputs, each slot drives a group / device /
   channel, latest change wins. See "Input routing" under 1.4 for the background. Feasible with our vendored nih-plug:
   `Params::param_map()` can be built at load (an array of FloatParams, `#[nested(array)]` or a
   hand-written `Params` impl), so the count can come from the config; names are fixed per load
   (CLAP/VST3 rescans aren't exposed) → renamed slots show after "Reload plugin"
2b. **Automation slot controls** (rc.5 has group/device dimmer as a DCA on the brightness
   channels – dimmer, or RGB/W when a fixture has none): next, group colour and group FX
   controls; per device in the patch a "Controls" tab with checkboxes which channels a group /
   device control acts on (for fixtures whose mode is set up oddly; RGB as fallback for scaling)
3. **Note cheat sheet** – built (rc.4): Patch → "Note cheat sheet …", text or PDF
3b. **Functions** (docs/concept-functions.md): JS engine for RGB matrix, sub-tab in Patch
4. later: host compatibility (Cubase/Live/Logic), the rest of the inputs
5. last: **RDM** (stays on the list)
6. far future: **standalone app** (nih-plug standalone target) – only after the functions exist:
   set up without a DAW, live with pads / audio trigger, main instance outside the DAW (trigger
   instances send to it). Needs MIDI clock input for tempo; always the main instance; offered
   next to the plugin in the installer

## Beginner friendliness (UX review 2026-12-29)

Biggest levers first:
- [x] "No light?" check key (header/status pill): goes through output on, blackout, master,
      MIDI arriving, note mapped, packets out, node found – and says the first thing that's wrong
- [x] MIDI learn: in the patch "Learn" on a line/channel, play a note in the DAW → assigned.
      Replaces most of the MIDI channel → universe/block thinking for beginners
- [x] Setup wizard on first start (3 screens: where does the light go – scan network/USB; which
      lamps – add device; which MIDI channel – learn/test), quick start card stays as reminder
- [x] Simple / Expert mode: a small switch in the header (not buried in Settings), new installs
      start in Simple. Simple hides sACN priority, refresh rate,
      changes only, per-channel priority, HEX values, lock, DMX in, OSC … ("Allow external
      input" stays as a separate functional switch in Inputs)
- [x] Tabs: Live · Patch · Fixtures · Inputs · Settings (Live stays left); the network
      monitor as a tool key ("Check network") instead of its own tab
- [x] Words: technical terms may stay (English UI keeps them – rewording doesn't always help);
      German may be simplified. Every technical term gets its explanation in the "?" help mode
- [x] Hints: fewer always-visible grey help lines, more behind the "?" help mode; the "?" gets
      a first-start pointer so people find it. Nothing important only in a hover
- [ ] One primary action per screen (amber key), everything else plain
- [x] Live values default to %, DEC/HEX only in expert mode
- [x] Note cheat sheet: print/PDF "which note does what" per song/patch (from the address plan)
- [x] Quick start step 3 jumped to Settings – the MIDI mapping is in Inputs now (fixed)

## 1.4 rc.3 (from testing rc.2)

Inputs tab – order and look:
- [x] Order: 1. role (Main Instance / Audio Trigger Instance) right in the section head, no extra
      "Role" line · 2. MIDI channels · 3. routing (sources → targets) · 4. input devices · 5. DMX in
- [x] Main instance: switch "Allow external input" (off by default). Everything that isn't the
      MIDI of the plugin's own track counts as external: audio trigger (own audio and trigger
      instances), MIDI devices, OSC, DMX from the network.
      Off: only role, MIDI channels and tempo are shown – and nothing external is taken in.
      On: sources, routing and devices appear. Off really switches them off (nothing hidden keeps
      running); the settings stay, so switching back on brings everything back.
      If a trigger instance says hello while it is off: a hint "Kick is there – switch on
      external input to use it"
- [x] Only what is routed is taken in: a MIDI device, an OSC sender, a trigger instance or a DMX
      input does nothing until it has a row in the routing. No route = no effect (shown as
      "not routed" next to the source)
- [x] Name field only for a trigger instance
- [x] Trigger instance: header reduced (no Master/Out …), all other tabs greyed out (not hidden),
      the view limited to the audio trigger part
- [x] OSC is no section of its own: an input device of the type "OSC (port …)" next to MIDI devices
      ("Input devices": MIDI, OSC, later more)
- [x] Split the port: "Local Trigger Port (OSC)", default 7770, always 127.0.0.1 only – just for
      trigger instances, under the instance role / in Settings. External OSC is an input device of
      its own with its own port (e.g. 8000), only when added; config keys `trigger_port` and
      `osc_eingang = <port>`

Audio trigger:
- [x] Threshold draggable on the meter with the mouse, two handles: top (on) and bottom (off) =
      hysteresis; numbers stay as fields
- [x] Hold-off stays (important)
- [x] Modes: Momentary (on while above the bottom threshold – long notes keep going),
      One-shot (fixed note length), Latch (each hit toggles on/off)
- [x] Several targets per trigger (see routing)

Routing (proposal, decide):
- [x] One table "source → target" in the main instance. Sources: trigger instances (by name),
      tempo clocks (beat × ¼ … 8, bar, triplets), MIDI devices, OSC. Targets: group / device /
      channel from the patch, or MIDI channel + note. Per row: mode, velocity fixed/dynamic
- [x] Trigger instances find themselves: each one gets a random ID once (saved in the project),
      the user never sees or types it. The routing picks sources from the live list by name; the
      ID only keeps the link when the instance is renamed. Same name twice → warning
- [x] Heartbeat once a second ("hello, I am Kick", with bypass state). No heartbeat for ~3 s →
      entry grey ("not reachable"); bypassed → yellow; the list updates itself
- [x] Patch shows which source drives a line (badge "← Kick")
- [x] Tempo: besides strobe on tempo, tempo as a source in the routing (pulses on n targets)

Tabs:
- [x] Tab "Fixtures" = Library + My Fixtures in one tab with sub-tabs "My Fixtures" /
      "Fixture Library" (as in Add Device) – frees room in the tab row

## 1.4 (from testing 1.3.0)

Features
- [ ] RDM (discovery, addressing, sensors)
- [x] Installers for Windows, macOS and Linux (rc.2; signing later)
- [x] Header rework "rack unit" (labels column, Blackout/Output as keys, universe plaques,
      MIDI window, tools cluster) – everything top-aligned, the patch line ends level with
      the "ART-NET · sACN …" line under the logo
- [x] Network monitor: *Mark overlaps* on by default
- [x] Live: clear status when something overrides MIDI
  - **OVERRIDE** (a fader was moved, MIDI takes over again on the next note): yellow lamp +
    "Override active (n channels)" in the header and the folded bar, click = jump to it,
    a key "Reset faders" right there
  - **LOCK** (fader locked, holds even against MIDI – the dangerous one live): the same, but
    the lamp blinks slowly (about 1 Hz, never fast – no strobe in the GUI) and says
    "LOCK active (n channels) – MIDI is ignored there"
  - both also in the compact bar, so they are seen with the header folded

- [x] **Inputs tab** (rc.2): trigger instances (user picks main/trigger per instance, warning on
      two mains), audio trigger, strobe on tempo (DAW/fixed/tap), MIDI devices, OSC in, DMX input
      routes (HTP / input wins / pass-through), MIDI mapping moved from Settings
- [x] Network outputs: "changes only" per output, sACN per-channel priority (rc.2)
- [ ] Inputs: still open – automation slots (below), dimmer pulse on tempo for fixtures without a
      strobe channel, OSC output of hits to other apps
- [ ] **Input routing** (new tab "Inputs"), for an easy switch from other DAW light setups:
  - **Automation slots**: plugin parameters the host can automate (any DAW, REAPER's parameter
    modulation = sound-to-light for free). Count set in Settings (start 32, then 64/128 …),
    takes effect after "Reload plugin" (CLAP/VST3 want a fixed parameter list); stable IDs
    "slot_001 …" so saved automation survives. In the patch: per channel "MIDI" or "Automation
    slot n"; the slot takes the channel's name ("Warp M · Pan") or a custom name. Prototype
    first: can nih-plug build the list at load from the config, do names update without reload?
  - ~~OSC input~~, ~~Art-Net/sACN input~~, ~~merge rule~~ – done in rc.2/rc.3

- [ ] **Host compatibility Cubase, Ableton Live, Logic Pro** (besides REAPER)
  - Logic: needs an **Audio Unit (AUv2)** – build it from our CLAP with clap-wrapper-rs
    (`export_auv2!`), as AU instrument so the instrument track feeds it MIDI; check with `auval`
    in CI on the macOS runner
  - Cubase + Live: VST3 (have it); check with pluginval in CI
  - automation slots must work in all three (Live: only shown after "Configure"; check names,
    IDs, count change + reload)
  - poly aftertouch per host (Cubase Key Editor, Live MPE/expressions, Logic) – document what
    works where; notes + velocity work everywhere
  - macOS: first network access triggers "Allow … to find devices on the local network" for the
    host app – mention in README/installer
  - per-host quick start in the README (track type, routing, where the plugin shows up)
- [x] Windows: the VST3 is a folder by spec (bundle) – the installer gives it the plugin icon
      (desktop.ini + assets/installer/PlugIn.ico – the MIDI socket – at the bundle root, folder attribute +s) so it looks like one
      plugin in Explorer; a ZIP can't carry that attribute. macOS already shows one item.

Look (small)
- [x] Settings → MIDI channel → universe/block: rows aligned (DMX range and × key sit lower than
      the rest), × keys as small as elsewhere
- [x] Fixture editor ranges: label fields wider (the room is there), drop-downs as wide as the
      widest entry
- [x] Patch / My Fixtures: the ▸ expand arrows sit too far right and get cut by the table –
      move them left
- [x] Scrollbar overlaps the right edge of the panels – a few pixels inset
- [x] Expanded patch row: MIDI channel / note columns show in monospace – same font as the rest

## Ideas / to discuss

- [ ] **Building blocks triggered by notes** – concept: docs/concept-functions.md (take over as
      much of QLC+ as possible, same names/options): the "when"
      stays in the DAW, the "what" may be prepared in the plugin – no cue lists with GO, no own
      timeline. Scene (a look, fade in/out), Chaser (steps on DAW tempo), Effect (waves, chases,
      matrix patterns, pan/tilt shapes with phase over a group). Order: scenes with fade →
      chasers → effects. Rules: brightness HTP, the rest latest wins; Live tab and "No light?"
      show which block drives a channel.
  - **Multi mode per trigger note:** velocity ranges choose *which* block/variant (like the value
    ranges of a fixture channel), e.g. 1–31 scene A, 32–63 scene B …; strength then fixed or by
    aftertouch. Normal mode: velocity = strength. Zones shown in the patch and on the note cheat
    sheet.

- [ ] **QLC+ import of functions** (to discuss, market analysis first): today only fixtures/patch/
      outputs come over. Idea: turn QLC+ functions into MIDI the DAW plays –
      Scene → one chord (note per channel, velocity = value), Chaser/Sequence → a MIDI clip of
      steps (hold/fade as note length / poly aftertouch ramps), Show (timeline) → a whole .mid
      with one track per QLC+ track, Collection → several at once. EFX / RGB Matrix only rendered
      (sampled) or later. Limits: 7-bit velocity, only channels that have a note, 16-bit channels.
      Market check (2026-12-30): the common setup is REAPER → loopMIDI → QLC+, with scenes/chasers
      programmed in QLC+ and triggered by notes from the DAW. No tool converts QLC+ functions to
      MIDI or into a DAW plugin. Best path: import functions as plugin scenes/chasers that keep
      the SAME trigger notes the QLC+ Virtual Console used (read from the .qxw) → existing DAW
      projects keep working without QLC+ and loopMIDI. Baking to MIDI clips second (for Shows).
- [ ] **What grandMA2 can that we can't** (to discuss): cues with fade/delay times, presets/
      palettes, effects engine (waves with phase over a group), programmer/selection, executors,
      MIDI Show Control, timecode (we have the DAW timeline instead). Candidates to win those
      people: fade times, scenes/presets recalled by one note, a small effects engine.

- [ ] Easier fades in the timeline (originally: “pitch-shift-like” fades). Today: poly
      aftertouch. Possible: a fade/release time per channel in the fixture file.
