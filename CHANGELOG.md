# Changelog

All notable changes to OPTS are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each user-visible change gets a
line under *Unreleased* when it lands on `master`; the milestone or issue is named in
brackets.

## Unreleased

### Added

- Control protocol 1.40.0: `rail.trains` lists the AI rail vehicles on the network, with lane,
  distance, direction, speed, the route ahead and whether each runs a timetable (M-0113, OPTS-153 probe).
- The editor's content model is OPTS-native: OPTS reads OMSI files and never writes them
  (ADR-0059); the editor's implementation strategy and decisions are recorded (ADR-0060, M-0051).

### Fixed

- The in-simulation vehicle menu no longer rebuilds every frame, which removed its background
  and broke clicks. A real mouse-click check in the game is still open (OPTS-154, OPTS-147).
