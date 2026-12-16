Gesit for Linux (x86_64), built on Ubuntu 22.04 with built-in speech to text (whisper.cpp, on the processor).

Needs a GNOME or KDE desktop on Wayland.

1. Put the program where you keep your own programs, then let it set itself up:
     mkdir -p ~/.local/bin
     cp gesit ~/.local/bin/
     ~/.local/bin/gesit setup
   `gesit setup` writes the config, adds Gesit to the application menu and downloads the speech model (60 MB, once).
2. Open Gesit from the application menu. The first time, your desktop asks once to share the screen and allow control.
3. Settings, Model: choose the provider. Claude Code needs `claude` installed and signed in.

If something fails: `gesit doctor` tells you which runtime tool is missing, and the log is named on the About page.
