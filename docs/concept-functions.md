# Concept: functions (scenes, chasers, EFX, RGB matrix …) triggered by notes

Status: agreed direction (2026-12-30), not built yet. Decisions: RGB matrix patterns via an
embedded JS engine (option A); the functions live as a sub-tab of **Patch**, not as a tab of their
own; built after automation slots and the note cheat sheet.

## Idea in one sentence

The **when** stays in the DAW timeline, the **what** may be prepared in the plugin: functions
like in QLC+, each started by a MIDI note (or by the routing: audio trigger, tempo …). No cue
lists with GO, no timeline of our own – the DAW is the timeline.

We take over as much of QLC+ as makes sense, with the **same names and the same options**, so
QLC+ users find their way at once and a QLC+ workspace can be imported almost 1:1.

## QLC+ function types → MIDI2DMX

| QLC+ | MIDI2DMX | Notes |
|---|---|---|
| **Scene** | yes | values for channels (full 0–255), fade in / fade out |
| **Chaser** | yes | steps = other functions; per step fade in / hold / fade out; run order Loop / Single shot / Ping-pong / Random; direction forward / backward; speed modes Default / Common / Per step; tempo type **Time** or **Beats** (beats follow the DAW tempo) |
| **Sequence** | yes | a chaser whose steps carry their own values (inline scenes on a fixed set of fixtures) |
| **EFX** | yes | algorithms Circle, Eight, Line, Line2, Diamond, Square, Square choppy, Square true, Leaf, Lissajous; width / height / X-Y offset / rotation / start offset; propagation Parallel / Serial / Asymmetric; fixture order and per-fixture reverse; mode Position / Dimmer / RGB; relative mode |
| **RGB Matrix** | yes | works on a fixture group laid out as a grid; patterns (QLC+ ships ~60: fill, gradient, stripes, marquee, plasma, fire, waves, strobe, starfield …); start / end colour; control mode RGB / White / Amber / UV / Dimmer / Shutter; blend Normal / Mask / Additive / Subtractive |
| **Collection** | yes | several functions at once |
| **Script** | partly, later | startfunction / stopfunction / wait / setfixture / blackout / label / jump – **no** systemcommand (would run programs) |
| **Show** (timeline) | import only | becomes a MIDI file: each show item = a note that starts its function for its length → drop into the DAW |
| **Audio / Video** | no | the DAW plays audio |
| Virtual Console | no (import only) | its MIDI input mappings tell us which note started which function → kept on import |

## Triggering

Every function can have a **trigger**: MIDI channel + note, optionally a **velocity zone**
(multi mode), or a row in the routing (audio trigger, trigger instance, tempo, MIDI device, OSC).

- **Behaviour** (like QLC+ buttons): *Momentary* – runs while the note is held (default);
  *Toggle* – each note-on starts / stops; *One-shot* – runs once (chaser single shot, scene with
  fade-out after a set time).
- **Velocity** = the function's intensity (QLC+ has the same "function intensity"), scaled on
  brightness channels only.
- **Poly aftertouch** on the held note = speed (chaser, EFX, matrix) or intensity (scene) – set
  per function.
- **Multi mode** per trigger note: velocity ranges pick *which* function / variant (1–31 scene A,
  32–63 scene B …, default 4 or 8 equal zones); intensity then fixed or by aftertouch. Switching
  zones on a held note crossfades with the new function's fade-in.

## Who wins on a channel

Same rules as QLC+ and most desks:

- **Brightness channels (dimmer, and RGB/W when the fixture has no dimmer): HTP** – the highest
  of single notes and running functions.
- **Everything else (colour on fixtures with a dimmer, position, gobo …): LTP** – the latest
  started function or note wins; when it stops, the previous one comes back.
- Faders in Live (override / lock) stay on top, as today.
- **Transparency:** the Live tab shows per channel what drives it right now (note, function name),
  "No light?" knows functions, and a function that runs shows a lamp in the Functions tab.

## Editing

A sub-tab **Functions** inside Patch (QLC+ calls it Function Manager). A list on the left by type
(as in QLC+), the editor on the right.

- **Scene:** pick fixtures / a group, set values with the same faders as in Live – or the quickest
  way: set the look in Live and press **"Save as scene"**.
- **Chaser / Sequence:** a step list with fade in / hold / fade out per step, beats or seconds.
- **EFX:** a preview of the path (as in QLC+), fixtures in order.
- **RGB Matrix:** a grid preview with the pattern running.
- Every function: name, trigger (with **Learn**), behaviour, what aftertouch does.

Functions live **in the patch file** (they belong to these fixtures): a `[functions]` section, so
a patch and its functions travel together.

## Import from QLC+

The existing QLC+ import (fixtures, patch, outputs) gets: scenes, chasers, sequences, EFX, RGB
matrices, collections – and the **trigger notes** from the Virtual Console's MIDI input mappings.
So an existing REAPER project that sent notes to QLC+ through loopMIDI keeps working with the
plugin, without QLC+ and loopMIDI. A QLC+ Show becomes a .mid file.

Fixture IDs map through the import's fixture table; channels without a counterpart are listed.

## RGB matrix patterns – decision needed

QLC+'s patterns are small JavaScript files (Apache-2.0, like the fixture library we already ship).

- **A – embed a small JS engine** (e.g. QuickJS): all ~60 patterns 1:1, users' own QLC+ scripts
  work too, the import is exact. Costs: a bigger plugin, a script runs every frame per matrix.
- **B – port the most used ones to Rust** (fill, gradient, stripes, marquee, plasma, fire, waves,
  strobe, random, starfield): small and fast, but import falls back to "nearest pattern".

## Phases

1. Engine for running functions + merge rules; **Scene** with fade, trigger, learn, multi mode,
   "Save as scene" from Live; Functions tab.
2. **Chaser / Sequence** (time and beats on the DAW tempo).
3. **Collection**, **EFX**.
4. **RGB Matrix** (A or B).
5. **QLC+ import** of functions + Virtual Console trigger notes; Show → .mid.
6. **Script** (subset).

All of it runs in the sender thread at frame rate (≈44 Hz), nothing in the audio thread.
