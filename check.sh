#!/usr/bin/env bash
# Fails if two files in `lines` hold the same number, like two changes that are
# fine alone and wrong together.
set -euo pipefail
twice="$(cat lines/*.txt | sort | uniq -d)"
[ -z "$twice" ] || { echo "Used twice: $twice"; exit 1; }
echo "Every number is there once."
