#!/usr/bin/env bash
set -euo pipefail
# Format, lints, tests, and the website and CV builds. The recipe is in the Makefile.
exec make check
