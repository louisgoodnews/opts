# Coordinate frames of `traffic.dump` and the camera commands

For visual checks that put the camera next to an AI vehicle (OPTS-141).

| Command | Frame of `x`, `y` |
| :--- | :--- |
| `traffic.dump` (`shown[].x`, `.y`) | Session frame: OMSI axes, metres from the south-west corner of the session's **start tile** |
| `vehicle.get`, `camera.teleport` | Absolute OMSI position: metres from tile (0, 0) |

On a map with a uniform 300 m grid:

```text
absolute.x = start_tile.x * 300 + dump.x
absolute.y = start_tile.y * 300 + dump.y
```

The tile in the formula is the start tile of the session, not the tile the agent is on: an agent on another
tile has a `dump.x` or `dump.y` outside 0 to 300. On a map with a real-world grid the tile pitch is not 300 m;
`TileGrid::local_to_absolute` (`crates/opts-types/src/grid/coords.rs`) does the conversion.

`traffic.dump` gives no height. Take `z` from `vehicle.get` or `terrain.height` near the spot.

Where this comes from in the code:

- Lane segments are built with the tile's offset from the start tile
  (`crates/opts-world-load/src/tile_build/begin.rs`, `job.tile_offset(key)`), and `traffic.dump` reports the lane
  pose unchanged (`crates/opts-game/src/control_traffic.rs`).
- `camera.teleport` converts with `absolute_to_local` (`crates/opts-game/src/control/teleport.rs`).

Checked in a game run on 2026-12-04 (start tile (6, 16), see OPTS-141): a camera placed with the formula saw the
vehicle at the expected place. The general statement above is read from the code.
