# Notes for Claude – MIDI2DMX repo

## Release notes

Every release note of a full release (not rc/beta/alpha) starts with two short lines for users:

```
News-DE: MIDI2DMX <Version> ist da: <ein kurzer Satz mit dem Hauptfeature>
News-EN: MIDI2DMX <Version> is out: <one short sentence with the main feature>
```

- One sentence each, the main feature only – no list, no technical detail.
- The release text is built by CI from the top section of `CHANGELOG.md`
  (`.github/workflows/build.yml`, step "Release-Notizen zusammenbauen"), so the two lines go
  first in that section, right under the `## <Version> (<date>)` heading.
- Pre-releases (tags with rc/beta/alpha) get no News lines.
