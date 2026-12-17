#!/bin/sh
# Makes public/voice-<name>.mp3 from a recording: ./voice.sh en ~/Downloads/en.wav
# Her speed and pitch stay as recorded. A light compressor evens out loud and soft words, one fixed gain brings the
# whole recording to -16.2 LUFS, and a look-ahead limiter catches the few peaks above -2.5 dB that are left.
set -eu
cd "$(dirname "$0")"
soft="acompressor=threshold=-18dB:ratio=2:attack=5:release=120:knee=6"
loud=$(ffmpeg -hide_banner -nostats -i "$2" -af "$soft,ebur128=framelog=quiet" -f null - 2>&1 | awk '/ I: /{i=$2} END{print i}')
gain=$(awk "BEGIN{print -16.2 - ($loud)}")
ffmpeg -v error -y -i "$2" -ac 1 -af "$soft,aresample=192000,volume=${gain}dB,alimiter=limit=-2.5dB:attack=5:release=60:level=disabled,aresample=48000" -b:a 192k "public/voice-$1.mp3"
ffmpeg -hide_banner -nostats -i "public/voice-$1.mp3" -af "volumedetect,ebur128=peak=true:framelog=quiet" -f null - 2>&1 | grep -E "max_volume| I:|Peak:"
