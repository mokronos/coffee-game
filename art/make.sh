#!/bin/sh
# Regenerate all sprites and the animation review page.
cd "$(dirname "$0")" && .venv/bin/python build.py && .venv/bin/python review.py
