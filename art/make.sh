#!/bin/sh
# Regenerate all sprites, the map, what the light needs and the animation review page.
# The plants and stones are models: render them with sculpt.py after changing models/plants.py.
set -e
cd "$(dirname "$0")"
.venv/bin/python wardrobe.py
.venv/bin/python build.py
.venv/bin/python world.py
.venv/bin/python relief.py
.venv/bin/python review.py
