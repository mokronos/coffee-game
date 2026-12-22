#!/bin/sh
# Regenerate all sprites, the map and the animation review page.
set -e
cd "$(dirname "$0")"
.venv/bin/python build.py
.venv/bin/python world.py
.venv/bin/python review.py
