# Queue entry <UTC timestamp>-<short hash>

<!-- Template for docs/queue/entries/. Written by `python3 scripts/queue/queue.py add`; do not type it by hand.
     File name: 20270101T120000Z-ef65d5ed.md. Rule: docs/queue/README.md. Delete these hints. -->

- commit: <full hash of the code commit>
- short: <8 hex digits>
- branch: <agent/topic or master>
- recorded: <UTC time, YYYY-MM-DDTHH:MM:SSZ>
- subject: <first line of the commit message>
- tickets: <OPTS-NNN, ... or none>
- crates: <crate folder names under crates/, or none>
- workspace: <yes when a Rust or manifest file outside every crate changed, else no>
- files:
  - <path of each file the commit changed>
