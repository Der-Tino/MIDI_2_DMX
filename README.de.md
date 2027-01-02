<img width="1200" alt="Tino MIDI2DMX" src="docs/banner.png" />

> **MIDI₂DMX von Der-Tino** ist der neue Name von *MIDI ArtNet Bridge / DMX Bridge* (ab 1.3). Alte REAPER-Projekte laden es weiter; die alten `DMX Bridge.clap/.vst3` einmal löschen. Dein Konfig-Ordner zieht von selbst nach `Dokumente/Der-Tino/MIDI2DMX` um.


# MIDI₂DMX – MIDI → DMX als CLAP/VST3

*[English version](README.md)*

[![GitHub Sponsors](https://img.shields.io/badge/Sponsor-GitHub-ea4aaa?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/Der-Tino) [![Ko-fi](https://img.shields.io/badge/Support-Ko--fi-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/dertino)

Licht als MIDI-Noten in der DAW (gebaut und getestet für **Reaper**) – das Plugin schickt
die Werte direkt als **Art-Net** raus. Kein QLC+, kein virtuelles MIDI-Kabel, kein Hintergrund-Skript.

- Note = DMX-Kanal, Velocity = Wert, Poly-Aftertouch für Fades auf einer Note
- Eingebaute Fixture-Bibliothek (~1800 Geräte) plus eigene Fixtures
- Patch-Editor, Live-Bühnenvorschau mit Farben und Strobe
- Ausgabe per **Art-Net, sACN (E1.31), OSC oder OLA** oder **USB-DMX-Adapter** (Enttec DMX USB Pro
  und kompatible, Open DMX / FTDI, uDMX, Eurolite PRO, DMX4ALL)
- **Import aus QLC+**: Geräte, Ausgänge je Universum und eigene Fixtures
- Oberfläche auf Deutsch und Englisch (richtet sich nach der Systemsprache)

## Getestete DAWs

| DAW | Format | Stand |
|---|---|---|
| REAPER (Windows, macOS, Linux) | CLAP, VST3 | **getestet** – hier läuft das Plugin live |
| Cubase | VST3 | in der Testphase – sollte laufen, noch nicht bestätigt |
| Ableton Live | VST3 | in der Testphase – sollte laufen, noch nicht bestätigt |
| Logic Pro | Audio Unit | geplant |
| andere (Bitwig, Studio One …) | CLAP, VST3 | ungetestet |

Alles außerhalb von REAPER ist nach bestem Wissen und Gewissen geprüft, aber noch nicht auf der
Bühne erprobt. Rückmeldungen aus anderen DAWs – ob es läuft oder nicht – gern als GitHub-Issue.

## Installation

Zwei Wege, dasselbe Plugin:

| | Installer | Portable ZIP |
|---|---|---|
| Für | die meisten | Bühnen-PCs ohne Admin-Rechte, mehrere Versionen parallel, USB-Stick mit allem drauf |
| Aufwand | Doppelklick, CLAP/VST3 wählen, fertig | Dateien selbst in den Plugin-Ordner kopieren |
| Update | neuen Installer starten | alte Dateien überschreiben |
| Entfernen | *Apps* (Windows) / Deinstallier-Skript | Dateien löschen |
| Admin-Rechte | ja (System-Plugin-Ordner) | nein, wenn du den Benutzer-Ordner nimmst |

> **Vorab: Die Downloads sind nicht signiert.** MIDI2DMX ist ein privates Hobbyprojekt, und ein
> Signatur-Zertifikat kostet jedes Jahr Geld. Deshalb warnen Windows und macOS einmal beim Start des
> Installers (Details unten). Das ist bei unsignierter Software normal – achte nur darauf, dass die
> Datei von der [offiziellen Releases-Seite](https://github.com/Der-Tino/MIDI_2_DMX/releases/latest) kommt.

### Der einfache Weg: Installer

Auf der [**Releases-Seite**](https://github.com/Der-Tino/MIDI_2_DMX/releases/latest) unter *Assets*:

| System | Datei | Was er macht |
|---|---|---|
| Windows | `MIDI2DMX-windows-setup.exe` | CLAP und/oder VST3 nach *Gemeinsame Dateien*, VST3-Ordner mit Plugin-Symbol, Deinstallieren unter *Apps* |
| macOS | `MIDI2DMX-macos.pkg` | CLAP und VST3 nach `/Library/Audio/Plug-Ins` (unter *Anpassen* abwählbar) – kein `xattr` nötig |
| Linux | `MIDI2DMX-linux.zip` → `./install.sh` | nach `~/.clap` und `~/.vst3` (`sudo ./install.sh --system` für alle Benutzer, `--uninstall` zum Entfernen) |

Weil die Installer **nicht signiert** sind, fragt das System beim ersten Start einmal nach:

- **Windows:** *„Der Computer wurde durch Windows geschützt“* → **Weitere Informationen → Trotzdem
  ausführen**. Danach die übliche Admin-Abfrage.
- **macOS:** „kann nicht geöffnet werden, da Apple es nicht überprüfen kann“ → **Systemeinstellungen →
  Datenschutz & Sicherheit → Trotzdem öffnen**, dann das Paket noch einmal öffnen.

Eine Lizenz zum Abnicken zeigt der Installer nicht – MIDI2DMX ist freie Software unter der GPLv3, die
Lizenzdateien werden mitinstalliert. Deine Patches in `Dokumente/Der-Tino/MIDI2DMX` bleiben beim
Installieren und Deinstallieren unberührt.

### Von Hand (portable ZIP)

**1. Herunterladen:** Auf der
[**Releases-Seite**](https://github.com/Der-Tino/MIDI_2_DMX/releases/latest)
unter *Assets* die ZIP für dein System laden: `MIDI2DMX-windows.zip`,
`MIDI2DMX-macos-universal.zip` oder `MIDI2DMX-linux.zip`. Nicht den grünen
*Code*-Knopf nehmen – das ist der Quellcode.

**2. Entpacken.** Darin liegen `MIDI2DMX.clap` und `MIDI2DMX.vst3`. Du brauchst nur
eins davon – für Reaper **am besten CLAP**.

**3. In den Plugin-Ordner kopieren.** Den kurzen Pfad in die Adresszeile des Explorers
bzw. in Finder → *Gehe zu Ordner* einfügen; gibt es den Ordner noch nicht, einfach anlegen.

**Windows** (in die Adresszeile des Explorers einfügen)

| Format | Einfügen | Voller Pfad |
|---|---|---|
| CLAP | `%COMMONPROGRAMFILES%\CLAP` | `C:\Program Files\Common Files\CLAP` |
| VST3 | `%COMMONPROGRAMFILES%\VST3` | `C:\Program Files\Common Files\VST3` |
| CLAP ohne Admin-Rechte | `%LOCALAPPDATA%\Programs\Common\CLAP` | `C:\Users\<du>\AppData\Local\Programs\Common\CLAP` |

`MIDI2DMX.vst3` ist unter Windows ein Ordner – den ganzen Ordner kopieren.

**macOS** (Finder → *Gehe zu* → *Gehe zum Ordner …* oder ⇧⌘G)

| Format | Einfügen | Voller Pfad |
|---|---|---|
| CLAP | `~/Library/Audio/Plug-Ins/CLAP` | `/Users/<du>/Library/Audio/Plug-Ins/CLAP` |
| VST3 | `~/Library/Audio/Plug-Ins/VST3` | `/Users/<du>/Library/Audio/Plug-Ins/VST3` |

Das Plugin ist nicht signiert. Darum einmalig im Terminal die Quarantäne entfernen:

```bash
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/CLAP/"MIDI2DMX.clap"
```

**Linux**

| Format | Kurz | Voller Pfad |
|---|---|---|
| CLAP | `~/.clap` | `/home/<du>/.clap` |
| VST3 | `~/.vst3` | `/home/<du>/.vst3` |

**4. In Reaper:** *Options → Preferences → Plug-ins → CLAP* (bzw. *VST*) → **Re-scan**.
Dann **MIDI2DMX (Der-Tino)** auf die Licht-MIDI-Spur legen.

**5. Deine Einstellungen und Fixtures** liegen im Konfig-Ordner, den das Plugin beim ersten Start anlegt:

| System | Einfügen | Voller Pfad |
|---|---|---|
| Windows | `%USERPROFILE%\Documents\Der-Tino\MIDI2DMX` | `C:\Users\<du>\Documents\Der-Tino\MIDI2DMX` |
| macOS | `~/Documents/Der-Tino/MIDI2DMX` | `/Users/<du>/Documents/Der-Tino/MIDI2DMX` |
| Linux | `~/Documents/Der-Tino/MIDI2DMX` | `/home/<du>/Documents/Der-Tino/MIDI2DMX` |

Unter Windows ist es immer dieser Ordner im Benutzerprofil, auch wenn deine Dokumente
mit OneDrive synchronisiert werden. Unter *Einstellungen* kannst du einen anderen Ordner wählen.

**Update:** Neuen Installer starten – oder bei der ZIP die alten Plugin-Dateien überschreiben. Der Konfig-Ordner bleibt, wie er ist.
Das Plugin sagt Bescheid, wenn es eine neue Version gibt – es fragt einmal am Tag bei GitHub nach
und zeigt nur einen Link, heruntergeladen wird nichts. Unter *Einstellungen → Über* kannst du auch
Beta-Versionen einschließen oder die Prüfung abschalten.

## Schnellstart in Reaper

Reaper funktioniert ohne Umbauten:

1. Plugin auf die Spur mit den Licht-MIDI-Noten legen (**eine Instanz pro Projekt**) und
   unter *Einstellungen* die IP deines Nodes eintragen (oder nach Nodes suchen lassen).
2. Das war's mit der **CLAP**-Version: Sie schaltet für ihre eigene Spur **Prevent
   anticipative FX** ein (*Einstellungen → REAPER*, standardmäßig an). Reaper rechnet Spuren
   sonst rund 200 ms im Voraus – für Audio egal, aber das Plugin schickt Art-Net in dem
   Moment raus, in dem es gerechnet wird, das Licht käme also zu früh. Mit der **VST3**-Version
   von Hand: Rechtsklick auf die Spur → *Track performance options* → **Prevent anticipative FX**.

Neu eingerichtet? Der Tab *Live* zeigt einen **Schnellstart** mit den drei Schritten (Ausgang,
Geräte, MIDI-Zuordnung) und Knöpfen, die dorthin führen – bis alles eingerichtet ist.

Tipps:

- Tippen in Eingabefelder geht nicht? Im FX-Fenster **„Send all keyboard input to plugin“** einschalten.
- *Einstellungen → Reaper-Notennamen exportieren*, dann im MIDI-Editor
  *File → Note names → Load note names from file* – statt „C#-1“ steht dann „Washer: Rot“ da.

## Ausgänge und USB-DMX-Adapter

*Einstellungen → Ausgänge je Universum*: Pro Universum **Art-Net** (Standard-IP oder eigene IP),
**sACN / E1.31** (Multicast oder Unicast an eine IP – sACN zählt Universen ab 1, Universum 0 hier
ist sACN-Universum 1), **OSC** (`/<Universum>/dmx/<Kanal>` mit 0–1, wie QLC+), **OLA** (OLA-Dienst
auf diesem Rechner), **Enttec DMX USB Pro** (und kompatible wie DMXking ultraDMX oder Eurolite
USB-DMX512 PRO MK2), **Open DMX / FTDI-Adapter**, **uDMX**, **Eurolite USB-DMX512 PRO** (der alte
ohne MK2) oder **DMX4ALL USB-DMX** (Stage-Profi …) wählen. Bei sACN lässt sich die **Priorität**
einstellen (ein Hauspult mit höherer übernimmt), bei Open DMX die **Bildrate** (billige Klone
flackern manchmal – dann senken). Der Port kann auf *automatisch* bleiben. Ein Universum wird nur gesendet, wenn
ihm ein MIDI-Kanal zugeordnet ist. Oben im Fenster stehen alle Ausgänge mit ihren Universen, dem
Adapter, dem Port und ob er antwortet (grün), offen aber nicht bestätigt ist (gelb – ein Open DMX
kann nie antworten) oder nicht verbunden (rot).

- Enttec Pro, Open DMX und andere FTDI-Adapter brauchen den
  [FTDI-VCP-Treiber](https://ftdichip.com/drivers/vcp-drivers/) (bei macOS und Linux eingebaut).
- uDMX braucht unter Windows den WinUSB-Treiber, einmalig mit [Zadig](https://zadig.akeo.ie/) installieren.
- Linux: Benutzer in die Gruppe `dialout` aufnehmen (serielle Ports) bzw. eine udev-Regel (uDMX).

## Import aus QLC+

*Patch → ⋯ Patch-Datei → Aus QLC+ importieren …*: ein QLC+-Projekt (`.qxw`) auswählen – das Plugin
listet die, die es in Dokumente, Desktop und Downloads findet – oder den Pfad einfügen. Die `.qxw`
wird nur gelesen, nie geschrieben. Der Import legt einen **neuen eigenen Patch** mit allen Geräten an, übernimmt die **Ausgänge je Universum** (Art-Net-IP,
DMX USB, uDMX), ordnet Universen ohne MIDI-Kanal freie Kanäle zu und kopiert **deine eigenen
QLC+-Fixtures** nach *Meine Fixtures*. Szenen und Chaser gibt es hier nicht – die Show liegt als MIDI in der DAW.

## Gruppen und Adress-Plan

- **Kanäle** (*Patch*, ▸ vor einer Gerätezeile): alle Kanäle der Zeile mit der MIDI-Note, die sie bei
  jedem Gerät steuert. Mit *Eigene Belegung* gibst du einzelnen Kanälen einen beliebigen MIDI-Kanal und
  eine beliebige Note (gelb); diese Note steuert dann nur noch diesen Kanal. In der Datei:
  `noten=1.2=1:40` (Gerät 1, Kanal 2 → MIDI-Kanal 1, Note 40).
- **Geräte einer Zeile** (▸ bei Anzahl über 1): jedes Gerät kann einen eigenen Namen bekommen
  (z. B. *Stage Left* / *Stage Right*) und eine eigene Startadresse.
- **Gruppen** (Spalte *Gruppe* im Patch, *Gruppen …* für den Gruppen-Manager): Zeilen in Gruppen
  sortieren, z. B. *Stage Left*, *Stage Right*, *Blinder* oder *Ambience*. Patch, Live und
  Bühnenansicht sind danach geordnet. Der Gruppen-Manager legt Gruppen an, benennt sie um, sortiert
  und löscht sie und wählt ihren Bühnenplatz. In der Datei: `gruppe=Stage Left`.
- **Bühnenansicht** (*Live → Bühne → Ansicht: Bühne*): jede Gruppe steht an ihrem Platz – den
  *Bühnenplatz* (vorne / Mitte / hinten × links / Mitte / rechts) wählst du im Gruppen-Manager
  (*Patch → Gruppen …*). In der Datei: `bühne=front-left`. *Ansicht: Liste* zeigt alle Geräte nebeneinander.
- **Erster Start:** ein Beispiel-Patch (2 RGB-PARs in *Stage Front*, ein RGBW-Wash in *Stage Rear*)
  zeigt alles auf einmal; ersetz ihn durch deine Geräte. Die *Einstellungen* beginnen mit einer
  Hilfe-Box: eine Note = ein DMX-Kanal, 128 Noten = ein Block, 4 Blöcke (4 MIDI-Kanäle) = ein
  Universum, 16 MIDI-Kanäle = höchstens 4 volle Universen pro Plugin.
- **Ungespeicherte Änderungen** am Patch landen in `drafts/` und sind nach dem Schließen von Plugin
  oder REAPER wieder da; *Strg+S* speichert.
- **Adress-Plan** (*Patch → Geräte → Adress-Plan …*, öffnet ein eigenes Fenster): eine Zeile pro Lampe mit Startadresse (fürs Display) und
  DIP-Schaltern nebeneinander, Ausgang und MIDI-Noten; als Text kopieren, *Als PDF speichern* (nach
  `export/`, zum Weiterschicken) oder auf A4 *Drucken*.

## Lampentest und Netzwerk-Monitor

- **Fader** (*Live*): Ein bewegter Fader ist ein Override (der Fader-Bereich leuchtet gelb) und gilt,
  bis MIDI auf dem Kanal kommt; mit dem Schloss daneben bleibt er auch gegen MIDI stehen.
  *Fader zurücksetzen* / *Fader + Sperren zurücksetzen* geben die Kontrolle an MIDI zurück.
- **Lampentest** (*Live → Fader → Test*, der Bereich leuchtet rot): den *Test*-Taster eines Geräts
  oder *Alle testen* halten – an, solange gedrückt; mit *Test halten* rasten sie ein (Klick an, Klick aus),
  damit du zur Lampe laufen und prüfen kannst. Aufgeklappt legt pro Kanal ein *Test*-Häkchen fest, was auf
  255 geht (Standard: Dimmer und Farben – kein Strobe, kein Nebel; gespeichert in `test.txt`); alles
  andere geht auf den Ruhewert. Der Test überschreibt MIDI, Master und Blackout.
- **Testwerte:** Im Testmodus setzen ein Fader, *0* oder *Max* einen reinen Testwert (der Fader wird
  rot) – z. B. um einen Dimmer festzunageln, während du Farben prüfst. Testmodus aus = Testwerte weg;
  deine normalen Overrides darunter sind wieder wie vorher. Fader zeigen ihren Zustand: gelb =
  Override oder gesperrt, rot = Testwert.
- **Netzwerk-Monitor** (Tab): alle DMX-über-IP-Sender, die dieser Rechner sieht – **Art-Net** (UDP 6454)
  und **sACN/E1.31** (UDP 5568, Multicast-Universen 1–32 und Unicast) – je Universum mit Protokoll,
  Sender (IP:Port; *dieses Plugin* und *anderes Programm auf diesem PC* werden am Port unterschieden),
  sACN-Quellname und -Priorität, Paketen pro Sekunde und allen 512 Kanälen. Mehrere Sender auf einem
  Universum: **rot** mit den Kanälen, die beide beanspruchen, **gelb** ohne Überschneidung (geht nur,
  wenn der Node die Quellen zusammenführt). *Überschneidungen markieren* färbt diese Kanäle in der
  Ansicht rot. Die Ausgangstabelle zeigt, wohin jedes Universum geht (Art-Net-Broadcast oder feste IP,
  sACN-Multicast, USB …). USB-DMX anderer Programme an ihren Adaptern ist im Netz nicht sichtbar.
  *Memory* markiert jeden Kanal, der schon einmal über 0 war – praktisch, wenn
  eine MIDI-Note auf dem falschen Kanal landet. *Einstellungen → Netzwerk-Monitor → Phosphor* zeigt
  ihn wie ein Oszilloskop: Röhre mit Nachglühen und Überstrahlen in einer Messgeräte-Front – *INTENSITY*
  (schwache Spur bis überstrahlt), *FOCUS* (scharf in der Mitte), *SCALE ILLUM* (Rasterbeleuchtung),
  Tasten *MEMORY* / *CLEAR* und ein *CHANNEL*-Drehknopf, der rastend durch die Kanäle geht und Kanal
  und Wert im Fenster zeigt (Regler ziehen, Doppelklick = Standard; Hover oder Klick aufs Feld geht auch).
  *DISPLAY* zeigt die Werte als DEC, % oder HEX – oder **TRACE**: alle Kanäle als eine Strahl-Kurve,
  mit *CH / DIV* als Zoom (512 bis 16 Kanäle) und *POSITION* für den Block.
- **Im Hintergrund laufen** (Monitor): hört weiter zu und merkt sich (*Memory*), auch wenn der Monitor
  zu ist – zum Programmieren. Standardmäßig aus: dann kostet der Monitor auf dem Show-Laptop nichts.
  Unter Windows kann ein anderes Art-Net-Programm auf demselben PC Unicast-Pakete verpassen,
  solange der Monitor zuhört.

## Eingänge: MIDI-Kanäle, Tempo, Routing, Audio-Trigger

Der Tab **Eingänge**, von oben nach unten:

**Diese Instanz.** Die *Main Instance* hat den Patch und sendet das Licht – eine pro Projekt.
*Audio Trigger Instance*: Plugin auf eine weitere Spur legen (Kick, Snare, Gesang …), das hier
wählen und einen Namen geben. Sie sendet kein DMX, sondern macht aus dem Audio der Spur Treffer und
gibt sie über den *Local Trigger Port* an die Main Instance (OSC an 127.0.0.1, Port 7770 – nichts
verlässt den Rechner). Jede Trigger-Instanz meldet sich einmal pro Sekunde, die Main Instance
listet sie von selbst (grau = nicht erreichbar, gelb = umgangen). Der Rest des Fensters einer
Trigger-Instanz ist ausgegraut. Zwei Main Instances in einem Projekt bekommen eine Warnung.

**Externe Eingänge erlauben.** Alles außer dem MIDI der eigenen Spur ist extern: Audio-Trigger,
Trigger-Instanzen, MIDI-Geräte, OSC, DMX-Eingang. Aus (Standard) = nichts davon wird angenommen,
und das Fenster bleibt kurz.

**MIDI-Kanäle** → Universum/Block und Aftertouch – wie bisher.

**Tempo** aus der DAW, fest oder getippt.

**Routing – was löst was aus.** Eine Zeile pro Verbindung, *Quelle → Ziel*. Nur was geroutet
ist, wirkt. Quellen: Trigger-Instanzen, das Audio der eigenen Spur, Tempo (×¼ … ×8, jeder Takt),
MIDI-Geräte und OSC (alle Noten oder eine). Ziele: eine Gruppe oder ein Gerät aus dem Patch (dessen
Helligkeit), eine MIDI-Note oder – bei MIDI-Geräten/OSC – „wie MIDI aus der DAW“. Modi:
*Momentary* (an, solange die Quelle an ist – ein langer Ton zieht durch), *One-Shot* (feste
Länge), *Latch* (jeder Treffer schaltet um). Stärke: nach dem Treffer oder fest. Im Patch steht
an einer Gruppe „← Kick“, wenn sie aus dem Routing gesteuert wird.

**Audio-Trigger.** Eine Pegelanzeige mit zwei Griffen zum Ziehen: rot = ab hier an, orange =
darunter wieder aus – der Abstand ist die Hysterese, so flattert nichts. *Hold-Off* gegen
Doppel-Auslöser.

**Eingangsgeräte** (mit externen Eingängen): MIDI-Geräte direkt öffnen, und OSC von anderen
Geräten auf eigenem Port (Standard 8000; ⚠ in fremden Netzen besser nicht). OSC-Adressen:
`/midi2dmx/note <Kanal> <Note> <Velocity>`, `/midi2dmx/master <0–1>`, `/midi2dmx/blackout <0|1>`,
`/<Universum>/dmx/<Kanal> <0–1>` wie QLC+.

**DMX-Eingang** (mit externen Eingängen): ein Art-Net-, sACN- oder OSC-Universum in eines von
unseren – *HTP*, *Eingang hat Vorrang* oder *Durchreichen* (nur Kanäle, die wir nicht gepatcht
haben). Eigene Pakete werden nie gelesen.

**Optionen für Netzwerk-Ausgänge** (Einstellungen → Ausgänge, Expert-Modus): *Nur Änderungen*
(Keep-Alive einmal pro Sekunde, für WLAN-Nodes) und bei sACN *Nur gepatchte Kanäle beanspruchen*
(Priorität pro Kanal). Beides löst Konflikte mit anderen Sendern nicht allein – ein Node sieht so
oder so zwei Quellen. USB sendet immer das ganze Universum, ununterbrochen – so funktioniert DMX.

## Auch für Einsteiger gemacht

- **Einrichtungs-Assistent** beim ersten Start (und jederzeit unter Einstellungen): wohin das Licht
  geht (Netzwerk oder USB, Node-Suche), welche Lampen, welche Note was macht.
- **Simple / Expert** oben: Simple blendet aus, was ein Einsteiger nicht braucht (Wiederholrate,
  Ports, sACN-Priorität, DEC/HEX-Werte, Sperren …).
- **Kein Licht?** neben den Tabs geht die ganze Kette durch – Ausgabe, Blackout, Master, MIDI,
  Zuordnung, Netzwerk – und sagt, wo es hakt, mit einer Taste zur richtigen Stelle.
- **Noten lernen** im Patch (Zeile aufklappen): drücken, Note in der DAW spielen – fertig.
- **? Hilfe** erklärt alles, worüber die Maus fährt; *Begriffe* erklärt die Fachwörter.
- Tabs: Live · Patch · Fixtures (My Fixtures / Fixture Library) · Eingänge · Einstellungen;
  *Netzwerk prüfen* öffnet den Netzwerk-Monitor.

## Für die Bühne gebaut

- **Speichern während der Show lässt das Licht stehen:** Beim Neuladen (Patch, Fixture oder
  Einstellungen gespeichert) behält jeder Kanal, dessen Zuordnung gleich bleibt, Wert, Override und Sperre.
- **Konfig-Ordner kurz weg** (USB-Stick, Netz- oder Cloud-Ordner synchronisiert gerade): die letzte Show
  läuft weiter, oben steht es rot, Änderungen kommen an, sobald die Dateien wieder da sind.
- **Ausgabe heilt sich selbst:** Sollte das Senden je abstürzen, startet es sofort neu, und oben steht es.
- MIDI läuft im Audio-Thread ohne Sperren; dort kann nichts die DAW blockieren oder ausbremsen.

## Sicher auf deinem Rechner – vorsichtig in fremden Netzen

Das Plugin installiert keine Treiber, braucht keine Admin-Rechte und ändert keine Systemeinstellungen.
Es schreibt nur in seinen Konfig-Ordner (gespeichert wird über eine temporäre Datei, ein Absturz hinterlässt
also nie eine halbe Datei) und löscht nur, was du selbst löschst. Im Netz liest es nur die Release-Liste
auf GitHub für den Update-Hinweis. Drei Dinge solltest du wissen:

- **Broadcast erreicht jedes Art-Net-Gerät im Netz.** Im eigenen Netz ist das gewollt. Im Netz einer
  Location oder eines Festivals kann es auch *deren* Licht steuern (Strobes, Moving Heads), wenn dort ein
  Node auf demselben Universum lauscht. *Einstellungen → Nodes im Netz → Nodes suchen* zeigt jeden Node mit
  seinen Universen und markiert, welche unser Signal bekommen; *als Ziel* sendet nur noch an deinen Node
  (Unicast). Der Netzwerk-Monitor zeigt, wohin jedes Universum geht.
- **COM-Ports:** Ein USB-DMX-Adapter erscheint als serieller Port. Ein falscher Port schickt DMX-Daten an
  ein anderes Gerät (Arduino, Modem …). *automatisch* nimmt nur Adapter mit FTDI-Chip; andere Ports sind
  in der Liste mit ⚠ markiert.
- **Wie jedes Plugin läuft es in deiner DAW:** Ein Fehler darin kann die DAW mitreißen, ungespeicherte
  Änderungen am Projekt sind dann weg. Projekt speichern und die Show vor dem Gig einmal durchspielen.

## Das Prinzip

```
MIDI-Kanal  →  Universum + Block   (wie die Input-Blocks am X32)
Note 0–127  →  Slot im Block       (Note 0 = erster Kanal des Blocks)
Velocity    →  DMX-Wert            (1–127 → 2–255, 127 = voll)
Note-Off    →  Ruhewert            (aus der Fixture-Datei, Standard 0)
Poly-AT     →  ändert den Wert einer gehaltenen Note → für Fades
```

Standard-Zuordnung (unter *Einstellungen* änderbar):

| MIDI-Kanal | Universum | Block | DMX      |
|-----------:|----------:|------:|----------|
| 1–4        | 0         | 1–4   | 1–512    |
| 5–8        | 1         | 1–4   | 1–512    |
| 9–16       | aus       |       |          |

**Fades:** Eine Note über den ganzen Fade halten und im MIDI-Editor von REAPER ihre Kurve
zeichnen: die Lane *Poly Aftertouch* wählen und für diese Note zeichnen. Der Wert folgt der Kurve,
solange die Note liegt (0–127 → 0–255), Note Off schickt ihn auf den Ruhewert. Geht auf jedem
Slot, die Kurve gehört zur Note. Abschaltbar unter *Einstellungen → Auf Aftertouch hören*.
MIDI-CCs tragen keine Werte (nur All Notes Off beim Stop zählt).

## Die Tabs

| Tab | Was |
|---|---|
| **Live** | Lampentest, Bühnenansicht mit Live-Farben und Strobe, Fader pro Kanal, Strobe-Rechner (Hz/BPM) |
| **Patch** | mehrere benannte Patches; *+ Gerät hinzufügen* (Meine Fixtures oder Bibliothek – ein Fenster mit Suche); jede Zeile zeigt ihre MIDI-Noten; *Bearbeiten* öffnet ihre Fixture; Adress-Überschneidungen rot; Namen, Adressen und eigene Noten pro Gerät |
| **Meine Fixtures** | eigene Fixtures (Kanäle, Typen, Ruhewerte, Wertebereiche): neu, aus Vorlage, in Ordnern (z. B. pro Band), löschen, als QLC+-`.qxf` exportieren |
| **Fixture-Bibliothek** | ~1800 Geräte nach Herstellern, durchsuchbar; direkt zum Patch hinzufügen |
| **Netzwerk-Monitor** | wer im Netz Art-Net oder sACN sendet, je Universum, mit allen Kanalwerten und Überschneidungen |
| **Einstellungen** | Node-IP und Node-Suche, MIDI-Kanal → Universum/Block, Anzeige, Konfig-Ordner |

Größe (50–200 %) und Sprache stellst du oben rechts ein; die Fenstergröße am Griff unten
rechts oder am Rand des Reaper-FX-Fensters. **▲** klappt den Kopfbereich auf eine Zeile ein (Tabs,
aktiver Patch, Pakete/s) – mehr Platz für den Monitor. **?** schaltet den Hilfe-Modus ein: Bereiche
und Bedienelemente erklären sich beim Drüberfahren.

## Unterstützen

Bug gefunden? *Einstellungen → Über → Fehler melden* öffnet ein vorausgefülltes
[Issue-Formular](https://github.com/Der-Tino/MIDI_2_DMX/issues/new/choose).
Wenn dir das Plugin gefällt, kannst du es über
[**GitHub Sponsors**](https://github.com/sponsors/Der-Tino) oder [**Ko-fi**](https://ko-fi.com/dertino)
(ohne GitHub-Konto) unterstützen – auch über den ♥-Knopf im Plugin.

---

# Referenz

## Konfig-Ordner

Alles lässt sich im Plugin oder per Hand in einem Texteditor bearbeiten – **gespeicherte
Änderungen werden nach ca. 1 s automatisch übernommen**. Beim Speichern bleibt die
vorherige Version als `.bak` liegen. Zum Umziehen auf ein anderes Gerät den ganzen Ordner kopieren.

```
Der-Tino/MIDI2DMX/
├── config.txt            Art-Net-IP, Rate, MIDI-Kanal → Universum/Block, Ausgänge
├── patch.dmxpatch        Standard-Patch: Name | Fixture | Universum | Startadresse
├── patches/              weitere benannte Patches (Tour.dmxpatch, Club.dmxpatch, …)
├── fixtures/             eigene Gerätetypen, einer pro Datei (.fixture oder QLC+ .qxf),
│                         gern in Unterordnern (z. B. fixtures/Band XY/)
├── export/               als QLC+-.qxf exportierte Fixtures
├── ui.txt                Größe, Sprache, Hz/BPM, Notenanzeige, Update-Prüfung (alle Projekte)
├── update-check.txt      Ergebnis der letzten Update-Prüfung
└── reaper-notennamen/    Notennamen-Dateien für Reaper (per Knopf erzeugt)
```

### Fixtures – eigenes Textformat

`fixtures/meinpar.fixture` (Dateiname = Name im Patch; ältere Versionen nutzten `.txt`, die werden
einmal umbenannt):

```
name = Mein PAR
# Kanal | Typ | Bezeichnung | Ruhewert
1 | dimmer | Dimmer | 255
2 | rot    | Rot
3 | grün   | Grün
4 | blau   | Blau
5 | weiß   | Weiß
6 | amber  | Amber
7 | uv     | UV
8 | strobe | Strobe
  0-9    | offen       | kein Strobe        ← Wertebereiche für den Kanal darüber
  10-255 | strobe 1-25 | Strobe 1–25 Hz
```

**Kanaltypen:** `dimmer, dimmer_fein, rot, grün, blau, weiß, amber, uv, lime, indigo,
cyan, magenta, gelb, farbrad, farbmakro, cto, strobe, pan, pan_fein, tilt, tilt_fein,
pt_speed, gobo, gobo_rotation, prisma, prisma_rotation, fokus, zoom, iris, frost,
rotation, effekt, speed, nebel, wartung, sonst`

**Wertebereiche** (`von-bis | Funktion | Text`), entsprechen den Capabilities in QLC+:

| Funktion             | Bedeutung                                      |
|----------------------|------------------------------------------------|
| `offen`              | Licht an, kein Strobe                          |
| `zu`                 | Shutter zu, dunkel                             |
| `strobe 1-25`        | Strobe, über den Bereich 1 → 25 Hz (auch `strobe 60-1500 bpm`) |
| `zufall 1-20`        | Zufalls-Strobe                                 |
| `farbe #ff8000`      | Farbe auf Farbrad/Makro (auch `farbe rot`)     |
| `farbe rot grün`     | geteilte Farbe                                 |
| `aus`                | keine Funktion                                 |
| alles andere         | freier Text (Gobo 3, Auto-Programm …)          |

Ein Strobe-Kanal ohne eigene Bereiche bekommt automatisch: 0–9 offen,
10–255 = 1–25 Hz. **Die Schwelle (10) bitte an deiner Lampe prüfen.**

### Fixtures – direkt aus QLC+ (.qxf)

Kopiere deine QLC+-Fixture-Dateien (Windows: `C:\Users\<du>\QLC+\Fixtures\`)
einfach in `fixtures/`. Übernommen werden Kanäle, Modi, Default-Werte und Capabilities
inkl. Strobe-Hz und Farben. Das alte und das neue QLC+-Format werden erkannt.

### Patch

```
Washer   | generic_wall_washer_rgbw | 0 | 1
PAR      | generic_par_rgbwauv      | 0 | 9  | anzahl=12          ← PAR 1 … PAR 12 am Stück
Washer Q | meine_washer    | 0 | 105 | modus=8 Channel   ← Modus einer .qxf
```

Optionale Spalten: `modus=…` (oder einfach der Modusname), `anzahl=n` (oder `x12`),
`abstand=n` (Adressabstand, Standard = Kanalanzahl), `namen=Stage Left, Stage Right` und
`adressen=1, 40` (eigener Name / eigene Startadresse je Gerät der Zeile, `-` = am Stück).

Ein Fixture der Form `lib:<hersteller_modell>` (z. B. `lib:eurolite_led_par_56`) kommt
direkt aus der eingebauten Bibliothek – *Fixture-Bibliothek → Zum Patch hinzufügen*
macht das für dich, Bibliotheks-Fixtures müssen also nicht nach `fixtures/` kopiert
werden. In *Meine Fixtures* kopieren lohnt sich nur, wenn du sie ändern willst.

**Mehrere Patches:** Neben `patch.dmxpatch` kannst du benannte Patches in `patches/` anlegen
(*Patch → ⋯ Patch-Datei*: neu, speichern unter, umbenennen, löschen). Jede Plugin-Instanz merkt
sich ihren aktiven Patch im DAW-Projekt – verschiedene Songs oder Projekte können also
verschiedene Patches nutzen.

Die Generic-Vorlagen (Dimmer, RGB-/RGBW-PARs, Wall Washer, LED-Bar, Blinder, Strobe, Nebelmaschine,
Hazer, Moving Head) sind eingebaut und keine Dateien in `fixtures/`; *Meine Fixtures → Aus Vorlage …*
macht eine eigene Kopie, die du ändern kannst.

**Fixture-Kopien im Patch:** Beim Speichern legt ein Patch am Ende eine Kopie jeder eigenen Fixture
ab, die er benutzt. Fehlt eine Fixture-Datei (gelöscht, oder der Patch kommt von jemand anderem),
wird die Kopie benutzt; *In „Meine Fixtures“ übernehmen* in der aufgeklappten Zeile macht wieder eine
Datei daraus. Eine Datei in `fixtures/` gilt immer vor der Kopie.

Fehler (Tippfehler, Überschneidungen, Geräte ohne MIDI-Zuordnung) zeigt das Plugin
gelb/rot an. Es stürzt deswegen nicht ab, und die restliche Konfiguration läuft weiter.

## Live-Ansicht im Detail

- **Bühne:** eine Kachel pro Gerät mit Live-Farbe (RGBWA+UV, CMY, Farbrad/Makro × Dimmer).
  Strobe blinkt mit der eingestellten Frequenz, die Hz-Zahl steht in der Kachel.
  Shutter „zu“ wird dunkel dargestellt. Die Vorschau ist eine Annäherung: Ab etwa
  20 Hz kommt die Bildrate der GUI nicht mehr ganz mit.
- **Hz oder BPM:** unter Einstellungen umschaltbar. An jedem Strobe-Kanal gibt es einen
  Rechner: Wunschfrequenz eingeben → passender DMX-Wert und die MIDI-Velocity für Reaper.
- **Geräte & Fader:** pro Kanal ein Fader zum Testen, dazu die aktuelle Funktion
  („Strobe · 12.6 Hz“, „Farbrad: Rot“) und die MIDI-Note. Ein Fader-Wert gilt bis zum
  nächsten MIDI-Event auf diesem Kanal. „Alle auf Ruhewert“ setzt alles zurück.
- **Master/Blackout:** Hat ein Gerät einen Dimmer, wird nur der Dimmer heruntergezogen,
  damit die Farben sauber bleiben. Ohne Dimmer werden die Farbkanäle skaliert.

## Technisches

- Der Audio-Thread schreibt nur atomare Werte: keine Locks, keine Allokationen.
- Art-Net läuft in einem eigenen Thread mit 40 Hz Keep-Alive. Änderungen gehen sofort raus,
  aber nie schneller als ca. 44 Hz pro Universum. Netzwerkfehler werden automatisch behoben.
- „Art-Net Ausgabe“ aus = es wird gar nichts gesendet (z. B. wenn die Haus-Lichtanlage übernimmt).
- Master und Blackout sind Plugin-Parameter und lassen sich automatisieren oder auf einen Controller legen.
- Beim Stop sendet Reaper „All Notes Off“: alle Slots gehen auf ihren Ruhewert. Falls Reaper
  dabei zusätzlich CCs zurücksetzt: die stören nicht, CCs tragen im Plugin keine Werte.

## Selbst bauen

```bash
# einmalig: Rust installieren (https://rustup.rs)
cargo xtask bundle midi2dmx --release
# Mac (Intel + Apple Silicon in einer Datei):
cargo xtask bundle-universal midi2dmx --release
```

Ergebnis in `target/bundled/`. GitHub Actions baut bei jedem Push für Windows, macOS und Linux;
*Actions → Build → Run workflow* mit Release-Tag (z. B. `v1.2.0`) erstellt ein Release.

## QLC+-Fixture-Bibliothek

Die Fixture-Definitionen stammen aus dem Projekt [QLC+](https://www.qlcplus.org)
(Massimo Callegari und Mitwirkende) und stehen unter der Apache License 2.0
(`library/QLCPLUS-LICENSE.txt`). Sie sind komprimiert im Plugin eingebettet. Aktualisieren:

```bash
git clone --depth 1 https://github.com/mcallegari/qlcplus /tmp/qlcplus
python3 tools/update_library.py /tmp/qlcplus
```

## Lizenz

Tino MIDI2DMX – Copyright (C) 2026 Der-Tino und Mitwirkende

Freie Software unter der **GNU General Public License, Version 3** oder (nach deiner Wahl)
einer späteren Version, siehe [`LICENSE`](LICENSE). Kurz gesagt: Jeder darf das Plugin
gratis nutzen, verändern und weitergeben. Wer es weitergibt – verändert oder nicht –, muss
es unter derselben Lizenz und mit Quellcode tun. Ohne jede Gewährleistung.

Eingebundene Fremdkomponenten behalten ihre eigenen, GPL-kompatiblen Lizenzen:
QLC+-Fixtures (Apache 2.0), NIH-plug (ISC, `vendor/nih_plug` ist eine angepasste Kopie), vst3-sys (GPLv3),
`vendor/nih_plug_egui` (ISC), `vendor/egui-baseview` (MIT), Schriften Space Grotesk Bold, Share Tech Mono und Fira Sans SemiBold (alle SIL OFL 1.1) in `assets/fonts/`, serialport-rs (MPL-2.0), rusb (MIT) mit libusb (LGPL-2.1) für USB-DMX, socket2 (MIT / Apache-2.0) für den Netzwerk-Monitor.

Jeder Download hat einen Ordner `licenses/` mit `THIRD-PARTY-LICENSES.txt`: der Lizenz jeder Rust-Bibliothek im Build
(erzeugt von `tools/third_party_licenses.py`, das den Build auch stoppt, wenn eine Lizenz nicht zur
GPL passt), dazu die Lizenztexte von QLC+ und den Schriften. Die QLC+-Fixture-Dateien sind
unverändert, nur in eine Datei gepackt. Hersteller- und Produktnamen in der Fixture-Bibliothek
gehören ihren Inhabern und bezeichnen nur die Geräte.
