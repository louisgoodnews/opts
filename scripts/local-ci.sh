#!/usr/bin/env bash
# Starts the local CI (scripts/local_ci.py) on Linux and macOS; see --help and scripts/ci/README.md.
for python in python3 python; do
    if "$python" -c 'import sys; sys.exit(sys.version_info < (3, 11))' 2>/dev/null; then
        exec "$python" "$(dirname "${BASH_SOURCE[0]}")/local_ci.py" "$@"
    fi
done
echo >&2 "local-ci: Python 3.11 or newer is needed: https://www.python.org"
exit 2
