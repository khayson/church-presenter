#!/bin/bash
# Makes the film: three parts at the same time, then joined with the sound. ./render.sh film.mp4 [scale]
export CHROME_PATH="${CHROME_PATH:-C:/Program Files/Google/Chrome/Application/chrome.exe}"
R=~/.claude/skills/motionmaxxing/scripts; S=${2:-1}; mkdir -p parts
for p in "a 0 10" "b 10 20" "c 20 30"; do set -- "$1" $p; node $R/render.mjs index.html parts/$2.mp4 --from $3 --to $4 --scale $S > parts/$2.log 2>&1 & done; wait
printf "file 'a.mp4'\nfile 'b.mp4'\nfile 'c.mp4'\n" > parts/list.txt
ffmpeg -v error -y -f concat -safe 0 -i parts/list.txt -i audio/mix.wav -c:v copy -c:a aac -b:a 256k -movflags +faststart -t 30 "$1"
