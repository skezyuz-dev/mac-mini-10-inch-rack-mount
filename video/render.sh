#!/usr/bin/env bash
# Renders out/airflow.mp4 in a headless browser. Windows with Git Bash; needs Node and Edge or Chrome (set BROWSER).
# Usage: bash render.sh            the whole video, a few minutes
#        bash render.sh 4,10,43    only stills at those seconds
cd "$(dirname "$0")"; rm -f page.log; mkdir -p out
BROWSER=${BROWSER:-/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe}
P=$(mktemp -d "$PWD/edge.XXXX")  # a reused profile can hand off to a closing browser and quit
node server.js 47813 & SP=$!; sleep 1
"$BROWSER" --headless=new --no-first-run --autoplay-policy=no-user-gesture-required --user-data-dir="$(cygpath -w "$P")" --remote-debugging-port=0 "http://127.0.0.1:47813/render.html${1:+?still=$1}" >/dev/null 2>&1 & EP=$!
for i in $(seq "${LIMIT:-600}"); do grep -q DONE page.log 2>/dev/null && break; sleep 1; done
cat page.log; kill $EP $SP 2>/dev/null; grep -q DONE page.log && ! grep -q ERR page.log
