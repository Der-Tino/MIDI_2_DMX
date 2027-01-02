; MIDI2DMX – Windows installer (Inno Setup 6). Built by CI after `cargo xtask bundle` and
; tools/package.sh: iscc /DAppVer=1.4.0 installer\windows\midi2dmx.iss
; Installs CLAP and/or VST3 into the standard Common Files folders, gives the VST3 folder the
; plugin icon (desktop.ini, as the VST3 spec describes it) and keeps the licences next to the
; uninstaller. The user's patches in Documents\Der-Tino\MIDI2DMX are never touched.

#ifndef AppVer
  #define AppVer "0.0.0"
#endif

[Setup]
AppId={{6B0E7C1A-3F52-4D7B-9A2E-2D1D0C5B8F41}
AppName=MIDI2DMX
AppVersion={#AppVer}
AppVerName=MIDI2DMX {#AppVer}
AppPublisher=Der-Tino
AppPublisherURL=https://github.com/Der-Tino/MIDI_2_DMX
AppSupportURL=https://github.com/Der-Tino/MIDI_2_DMX/issues
AppUpdatesURL=https://github.com/Der-Tino/MIDI_2_DMX/releases
AppCopyright=Der-Tino and contributors
SourceDir=..\..
OutputDir=.
OutputBaseFilename=MIDI2DMX-windows-setup
DefaultDirName={autopf}\Der-Tino\MIDI2DMX
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=assets\installer\PlugIn.ico
UninstallDisplayIcon={app}\PlugIn.ico
UninstallDisplayName=MIDI2DMX (CLAP/VST3)
; GPLv3 is no contract to accept for using the software – no click-through page; the licence
; files go next to the uninstaller and the finished page says where
ShowLanguageDialog=auto
WizardImageFile=assets\installer\wizard-large-1x.bmp,assets\installer\wizard-large-2x.bmp
WizardSmallImageFile=assets\installer\wizard-small-55.bmp,assets\installer\wizard-small-110.bmp,assets\installer\wizard-small-138.bmp
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; installed files get the install time, not the build time – so Explorer shows what's new
TouchDate=current
TouchTime=current
; a DAW that has the plugin loaded keeps the file locked – ask to close it
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
de.TypeFull=Vollständig (CLAP und VST3)
en.TypeFull=Full (CLAP and VST3)
de.TypeCustom=Auswählen
en.TypeCustom=Custom
de.CompClap=CLAP – empfohlen für REAPER, Bitwig
en.CompClap=CLAP – recommended for REAPER, Bitwig
de.CompVst3=VST3 – für Cubase, Ableton Live, Studio One …
en.CompVst3=VST3 – for Cubase, Ableton Live, Studio One …

[Types]
Name: "full"; Description: "{cm:TypeFull}"
Name: "custom"; Description: "{cm:TypeCustom}"; Flags: iscustom

[Components]
Name: "clap"; Description: "{cm:CompClap}"; Types: full custom
Name: "vst3"; Description: "{cm:CompVst3}"; Types: full custom

[Dirs]
; the system attribute makes Explorer read desktop.ini → the folder shows the plugin icon
Name: "{commoncf64}\VST3\MIDI2DMX.vst3"; Attribs: system; Components: vst3

[Files]
Source: "target\bundled\MIDI2DMX.clap"; DestDir: "{commoncf64}\CLAP"; Components: clap; Flags: ignoreversion touch
Source: "target\bundled\MIDI2DMX.vst3\*"; DestDir: "{commoncf64}\VST3\MIDI2DMX.vst3"; Components: vst3; Flags: ignoreversion recursesubdirs createallsubdirs touch
Source: "assets\installer\PlugIn.ico"; DestDir: "{commoncf64}\VST3\MIDI2DMX.vst3"; Components: vst3; Attribs: hidden system; Flags: ignoreversion
Source: "installer\windows\desktop.ini"; DestDir: "{commoncf64}\VST3\MIDI2DMX.vst3"; Components: vst3; Attribs: hidden system; Flags: ignoreversion
Source: "assets\installer\PlugIn.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\bundled\README.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\bundled\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\MIDI2DMX\MIDI2DMX on GitHub"; Filename: "https://github.com/Der-Tino/MIDI_2_DMX"
Name: "{autoprograms}\MIDI2DMX\Uninstall MIDI2DMX"; Filename: "{uninstallexe}"

[Messages]
de.FinishedLabelNoIcons=MIDI2DMX ist installiert. In der DAW die Plugin-Liste neu einlesen (REAPER: Optionen → Einstellungen → Plug-ins → Erneut scannen).%n%nMIDI2DMX ist freie Software unter der GPLv3 – die Lizenz liegt im Installationsordner (Ordner licenses).
en.FinishedLabelNoIcons=MIDI2DMX is installed. Let your DAW rescan its plugins (REAPER: Options → Preferences → Plug-ins → Re-scan).%n%nMIDI2DMX is free software under the GPLv3 – the licence is in the install folder (folder licenses).
de.FinishedLabel=MIDI2DMX ist installiert. In der DAW die Plugin-Liste neu einlesen (REAPER: Optionen → Einstellungen → Plug-ins → Erneut scannen).%n%nMIDI2DMX ist freie Software unter der GPLv3 – die Lizenz liegt im Installationsordner (Ordner licenses).
en.FinishedLabel=MIDI2DMX is installed. Let your DAW rescan its plugins (REAPER: Options → Preferences → Plug-ins → Re-scan).%n%nMIDI2DMX is free software under the GPLv3 – the licence is in the install folder (folder licenses).
