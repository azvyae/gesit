Gesit for Windows (x64), built from Linux. It has never been run on Windows: this is a first test.

1. Unzip, then in PowerShell:
     mkdir "$env:LOCALAPPDATA\Programs\Gesit" -Force
     copy gesit.exe "$env:LOCALAPPDATA\Programs\Gesit\"
     & "$env:LOCALAPPDATA\Programs\Gesit\gesit.exe" setup
   `gesit setup` writes the config and adds Gesit to the Start menu.
2. Open Gesit from the Start menu. In its settings, Voice: choose Qwen3-ASR or
   Parakeet (each downloads its own program) or a speech server. This build has
   no Whisper.
3. Model page: the provider. Claude Code needs `claude` installed and signed in.

Modes: `gesit mode meeting`, `gesit mode coding`, `gesit mode assistant`, or the
Meetings page. `gesit panel` opens the panel.

Not on Windows yet: the tray icon and the on-screen bar (notifications instead),
and hearing what the computer plays. So in meeting and coding mode Gesit hears
only your microphone there; typing into the panel and its buttons work without.

If something fails: `gesit doctor`, and the log named on the About page.
