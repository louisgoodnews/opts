#!/usr/bin/env bash
# Sourced by the scripts that start the game with throw-away XDG_* folders (OPTS-198). The game
# finds its folders with the `directories` crate, which reads XDG_* on Linux only: elsewhere it
# would read and write the user's own settings and caches. So any other system stops here, with
# exit code 2, before the caller creates a folder or starts a program. Source it right after
# `set -euo pipefail`, before the positional parameters are read.
case "$(uname -s)" in
  Linux) ;;
  *)
    echo "${0##*/} needs Linux: the game ignores the XDG_* folders on $(uname -s) and would use the user's own settings and caches. Nothing was started." >&2
    exit 2 ;;
esac
