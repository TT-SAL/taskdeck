#!/bin/sh
# LEADLIGHT: rebuild everything in out1/ from these sources.
set -e
cd "$(dirname "$0")"
python3 -I bake.py                                   # textures + the diffused (opal) backdrops -> ../assets
node render.js "rest-photo|bg=photo" "popup-photo|bg=photo&hover=1" "rest-standin|bg=standin" "popup-standin|bg=standin&hover=1"
P=../../work/parts; mkdir -p $P                      # three cards at 3x for cards.png
node zoom.js "bg=photo" 1326 201 176 55 3 $P/c3_ruby.png
node zoom.js "bg=photo" 638 251 176 55 3 $P/c3_event.png
node zoom.js "bg=photo" 466 385 176 55 3 $P/c3_feed.png
python3 -I sheets.py                                 # cards.png, detail.png
python3 -I measure.py                                # brightness.md
