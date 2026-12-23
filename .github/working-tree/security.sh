#!/usr/bin/env bash
set -euo pipefail
# Dependency advisories. The recipe is in the Makefile.
exec make security
