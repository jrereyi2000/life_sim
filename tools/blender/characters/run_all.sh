#!/bin/sh
# Regenerates every character asset. About 8 minutes on 2 threads. PY = a Python with bpy, numpy, scipy, pillow.
set -e; cd "$(dirname "$0")"; PY=${PY:-/home/user/venv/bin/python}; export OMP_NUM_THREADS=2 OPENBLAS_NUM_THREADS=2
for s in ${@:-build_body weights morphs export_body}; do echo "== $s"; $PY $s.py 2>&1 | tail -4; done
