<!-- Generated from the settings registry by the test `reference_page_is_up_to_date`; regenerate with `UPDATE_SETTINGS_DOC=1 cargo test -p opts-game settings_registry`. -->

# Settings Reference

Every setting is declared once as a `SettingDescriptor` ([registry](../architecture/settings-registry.md)); this page, the settings screen, the saved file and the control-protocol commands `settings.list`, `settings.get`, `settings.set` and `settings.reset` all come from it. Values are stored as text in `settings.db`; *Applies* says when a change takes effect.

## Graphics

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `graphics.window_mode` | Window mode | `windowed`, `borderless`, `fullscreen` | `windowed` | at once, 15 s to confirm | available | Windowed, borderless or exclusive fullscreen. You get 15 seconds to confirm a change. |
| `graphics.resolution` | Window size | `1024x640`, `1280x720`, `1600x900`, `1920x1080`, `2560x1440`, `3840x2160` | `1920x1080` | at once, 15 s to confirm | available | Size of the window in pixels. You get 15 seconds to confirm a change. |
| `graphics.vsync` | Vertical sync | on / off | `false` | at once | available | Matches the frame rate to your display. Prevents tearing, can add a little delay. |
| `texture_filtering` | Texture filtering | `off`, `4`, `8`, `16` | `16` | at once | available | Sharper textures at an angle, small cost. |
| `look` | Look | `vivid`, `natural`, `bevy` | `vivid` | at once | available | Colour and contrast of the 3D world. |
| `graphics.hdr` | HDR rendering | on / off | `true` | at once | available | Renders the 3D view in high dynamic range and tones it down at the end, which keeps bright lights from clipping. Turn it off to save about 50 MB of video memory. |
| `graphics.default_fov` | Driver's view: field of view | whole number 0 to 120 | `0` | at once | available | The horizontal field of view of the driver's views, in degrees (30 to 120). 0 keeps each vehicle's own. A viewpoint you saved with its own field of view still wins. |
| `graphics.view_distance` | View distance | whole number 1 to 8 | `4` | at once | available | How far scenery objects are drawn, in steps of 150 m; the top step draws everything that is loaded. Tiles follow the tile radius. |
| `graphics.shadow_distance` | Shadow distance (m) | whole number 50 to 2000 | `300` | at once | available | How far the sun's shadows reach, in metres. Farther shadows cost frame time. |
| `graphics.light_distance` | Light distance (m) | whole number 50 to 2000 | `350` | at once | available | How far from the camera street lamps and other map lights give light, in metres. A fixed number of lights is shared among the nearest lamps. |
| `graphics.detail_distance` | Object detail distance (%) | whole number 25 to 800 | `200` | at once | available | How far the finer level of detail of scenery objects is kept: 100 % is the plain screen-size rule, 200 % keeps each level twice as far. |
| `graphics.shadow_detail` | Shadows of small objects | whole number 0 to 400 | `0` | at once | internal | How far small parts of scenery objects cast shadows: each part casts up to this many metres per metre of its radius (half the diagonal of its bounding box). At 100 a part with a 0.3 m radius casts to 30 m, one with 3 m to 300 m. 0 lets every part cast up to the shadow distance. |
| `graphics.shadows` | Shadow quality | `auto`, `off`, `low`, `medium`, `high` | `auto` | at once | available | Preset for the sun's shadows: cascades, shadow map size and edge filtering. Automatic picks one for this computer. |
| `graphics.static_merging` | Merge static scenery | on / off | `false` | at the next map load | available | Bakes the unmoving scenery of each tile into few large meshes, which can lower the processor load. Uses more memory, and hides or shows scenery in coarser steps. Applies at the next map load. |
| `graphics.water` | Water | on / off | `true` | after restart | available | Draws rivers, lakes and the sea of the map. Turn it off to see the ground below. |
| `graphics.weather_fog` | Weather: fog | on / off | `true` | at once | available | Draws the fog of the weather (distance haze and a fogged sky). Off shows the weather without fog. |
| `graphics.weather_clouds` | Weather: clouds | on / off | `true` | at once | available | Draws the cloud layer of the weather. Off keeps the sky and the dimmer light but hides the clouds. |
| `graphics.weather_precipitation` | Weather: rain and snow | `off`, `low`, `medium`, `high` | `medium` | at once | available | How many rain streaks or snowflakes are drawn around the camera at most (1500, 3000 or 6000). Light precipitation uses fewer. Off draws none. |
| `graphics.weather_wet_ground` | Weather: wet and snowy ground | on / off | `true` | at once | available | Darkens and smooths the ground and roads when it is wet, adds puddles and a snow cover. Off keeps them dry. |
| `graphics.rain_intensity` | Rain intensity | whole number 0 to 200 | `100` | at once | available | How strong rain is, in percent of what the weather says (100: as the weather): the drops that fall, how wet the ground and the roads are and how many puddles there are. 0 keeps the rain away, 200 is a downpour. |
| `graphics.snow_intensity` | Snow intensity | whole number 0 to 200 | `100` | at once | available | How strong snow is, in percent of what the weather says (100: as the weather): the flakes that fall and how deep the snow cover on the ground and the roads is. 0 keeps the snow away. |
| `graphics.weather_wet_objects` | Wet and snowy surfaces: vehicles and buildings | on / off | `false` | at once | available | Also darkens and smooths the paint and surfaces that are marked as wet-capable (vehicles, facades, objects) when it rains. Needs the ground setting on; off keeps them dry. |
| `graphics.tree_wind` | Trees move in the wind | on / off | `true` | at once | available | Tree crowns sway with the weather's wind, more in a storm. OMSI's trees stand still; this is an addition of OPTS. |
| `graphics.light_quality_mode` | Lighting quality mode | `automatic`, `custom` | `automatic` | at once | available | Automatic: OPTS picks the lighting level from the measured frame time. Custom: you choose every effect yourself and nothing changes by itself. Switching to custom keeps the level reached as the starting values; switching back to automatic starts again at the fullest level. |
| `graphics.light_shafts` | Sun rays | `off`, `low`, `medium`, `high`, `ultra` | `medium` | at once | available | Light shafts through the air (volumetric fog). The quality is the number of steps per ray: low 8, medium 16, high 32, ultra 64. Off draws none and costs nothing. |
| `graphics.light_night_shafts` | Rays at night | on / off | `true` | at once | available | Also draws light shafts at night, lit by the moon. Costs more at night because of the many lamps. |
| `graphics.light_lantern_cones` | Cones of street lamps | on / off | `true` | at once | available | Visible cones of light below street lamps and other lanterns. |
| `graphics.light_headlight_cones` | Cones of headlights | on / off | `true` | at once | available | Visible cones of light in front of vehicle headlights. |
| `graphics.light_cone_cap` | Most light cones | whole number 0 to 96 | `64` | at once | available | How many light cones are drawn at most at the same time, from 0 to 96. The nearest ones are kept. |
| `graphics.light_cone_depth_fade` | Soft cone edges | on / off | `true` | at once | available | Cones fade out where they meet walls and the ground instead of cutting through them. Needs an extra depth pass and costs frame time. |
| `graphics.mirror_count` | Mirrors | whole number 0 to 2 | `2` | at once | available | How many mirror pictures are rendered per update, 0 to 2. Every mirror in view shows a live picture; when more mirrors are in view they take turns. Each picture renders the scene again. 0 shows the vehicle's fixed mirror picture. |
| `graphics.mirror_rate` | Mirror update rate | `1`, `2`, `4` | `2` | at once | available | How often the mirror pictures are updated: every frame, every 2nd or every 4th frame. Less often is cheaper. |
| `graphics.glass_reflections` | Sky in glass | on / off | `true` | at once | available | Windows and other glass reflect the sky. |
| `graphics.bloom` | Bloom | `off`, `low`, `natural`, `high` | `off` | at once | available | A soft glow around very bright lights. It needs HDR rendering: with HDR off, no bloom is drawn. |
| `graphics.aa` | Anti-aliasing | `off`, `msaa4`, `smaa` | `msaa4` | at once | available | Smooths jagged edges. Off draws the raw edges, MSAA 4x multisamples them, SMAA smooths them after drawing (no multisampling). |
| `graphics.light_governor_target_fps` | Governor target frame rate | whole number 30 to 240 | `60` | at once | available | The frame rate the automatic lighting quality tries to keep. Without vsync it is the deadline; with vsync the deadline is your display's refresh interval, or this rate if that is lower. Frames that miss it by a wide margin make the quality step down; with no missed frames for a while it steps up again. |
| `graphics.ao` | Ambient occlusion | `off`, `on` | `off` | at once | available | Darkens creases and contact areas, such as under the bus and in the cabin. Needs anti-aliasing Off or SMAA; with MSAA 4x it has no effect. |
| `graphics.overlays` | Window and body overlays | `off`, `simple`, `full` | `full` | at once | available | Dirt, rain on the windows and condensation on vehicles. Off draws none of them and costs nothing. Simple draws the window overlays only. Full draws both. A raised setting applies to vehicles loaded from then on. |
| `graphics.exhaust` | Engine exhaust | `off`, `on` | `on` | at once | available | The exhaust plume of the vehicle you drive: puffs from the back of the engine on a cold start and under heavy throttle. Off draws none and costs nothing. On draws the plume, within the cap below. |
| `graphics.exhaust_particles` | Most exhaust puffs | whole number 4 to 48 | `12` | at once | available | How many exhaust puffs may be alive at the same time, from 4 to 48. The emitter waits when the cap is reached, so a lower value costs less and shows a thinner plume. |
| `graphics.material_model` | Material model | `legacy`, `audited` | `legacy` | at the next map load | available | How OMSI materials map to shine and reflection. Legacy keeps the look of earlier builds; Audited makes materials without a specular colour matte. Applies at the next map load. |

## Audio

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `audio.master` | Master volume | whole number 0 to 100 | `80` | at once | available | Overall volume of the simulator. |
| `audio.engine` | Engine volume | whole number 0 to 100 | `80` | at once | available | Volume of your vehicle's engine and drivetrain. |
| `audio.effects` | Effects volume | whole number 0 to 100 | `80` | at once | available | Doors, switches, horns and other one-off sounds. |
| `audio.ambience` | Ambience volume | whole number 0 to 100 | `60` | at once | available | Traffic, weather and city sounds. |
| `audio.interface` | Interface volume | whole number 0 to 100 | `60` | at once | available | Clicks and notification sounds. |

## Controls

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `controls.rebind` | Change a key or button | action (no stored value) | - | at once | not available yet (M-0035) | Choose your own keys, gamepad buttons and wheel controls. |
| `controls.head_tracking` | Head tracking (TrackIR) | on / off | `false` | at once | available | Turns the driver's view with the head pose of a TrackIR device, from the centre set by the reset. Off by default. Needs a device; the build without a device backend never moves the view. |
| `controls.head_tracking_gain` | Head tracking gain | number 0 to 2 | `1.0` | at once | available | How far the view turns per degree of head turn. Applies at once. |
| `controls.vehicle.battery` | Battery switch | input binding | `E` | at once | available | Switches the battery on or off. Hold to press the switch; the interior lights need the battery. |
| `controls.vehicle.engine_start` | Start engine | input binding | `M` | at once | available | Starts the engine (hold until it runs). Needs the battery on. |
| `controls.vehicle.lights` | Headlights | input binding | `L` | at once | available | Steps the light switch: off, side lights, dipped beam. |
| `controls.vehicle.parking_light` | Parking lights | input binding | `Shift+L` | at once | available | Turns the parking lights on or off. |
| `controls.vehicle.high_beam` | High beam | input binding | `F` | at once | available | Turns the high beam on or off. |
| `controls.vehicle.fog_rear` | Rear fog light | input binding | `Ctrl+F` | at once | available | Turns the rear fog light on or off. |
| `controls.vehicle.indicator_left` | Indicator left | input binding | `Numpad7` | at once | available | Sets the left indicator. |
| `controls.vehicle.indicator_right` | Indicator right | input binding | `Numpad9` | at once | available | Sets the right indicator. |
| `controls.vehicle.indicator_off` | Indicators off | input binding | `NumpadDecimal` | at once | available | Switches the indicators off. |
| `controls.vehicle.hazard` | Hazard lights | input binding | `B` | at once | available | Turns the hazard lights on or off. |
| `controls.vehicle.horn` | Horn | input binding | `H` | at once | available | Sounds the horn while held. |
| `controls.vehicle.wiper` | Wipers | input binding | `Ctrl+W` | at once | available | Steps the wiper mode up. Not bound by default: W is the throttle. |
| `controls.vehicle.door_1` | Door 1 | input binding | `NumpadDivide` | at once | available | Opens or closes the front door. |
| `controls.vehicle.door_2` | Door 2 | input binding | `NumpadMultiply` | at once | available | Opens or closes the second door. |
| `controls.vehicle.door_3` | Door 3 | input binding | `Shift+NumpadDivide` | at once | available | Opens or closes the third door (buses). |
| `controls.vehicle.door_4` | Door 4 | input binding | `Shift+NumpadMultiply` | at once | available | Opens or closes the fourth door (buses). |
| `controls.vehicle.door_clearance` | Door clearance | input binding | `NumpadSubtract` | at once | available | Releases or locks the doors for the passengers (buses and trams). |
| `controls.vehicle.door_central` | Open or close all doors | input binding | `NumpadAdd` | at once | available | Opens or closes all doors at once (buses). |
| `controls.vehicle.door_side` | Door side (tram) | input binding | `NumpadMultiply` | at once | available | Switches the doors that open between the right and the left side (trams). |
| `controls.vehicle.cabin_light` | Cabin light | input binding | `Ctrl+L` | at once | available | Turns the cab light on or off (buses and trams). A bus's three-position switch is stepped to on, or back to off. |
| `controls.vehicle.interior_driver` | Driver's light | input binding | `6` | at once | available | Turns the driver's cab light on or off. |
| `controls.vehicle.interior_lower_right` | Interior light, lower right | input binding | `7` | at once | available | Turns this interior light group on or off. |
| `controls.vehicle.interior_upper` | Interior light, upper deck | input binding | `8` | at once | available | Turns the upper deck lights on or off. |
| `controls.vehicle.interior_lower` | Interior light, lower deck | input binding | `9` | at once | available | Turns the lower deck lights on or off. |
| `controls.vehicle.microphone` | Microphone | input binding | `Q` | at once | available | Speaks to the passengers while held. |
| `controls.vehicle.ticket` | Hand over ticket | input binding | `T` | at once | available | Hands the passenger a ticket. |
| `controls.vehicle.ticket_change` | Ticket with change | input binding | `Ctrl+T` | at once | available | Hands over a ticket with change. |
| `controls.vehicle.ticket_take` | Collect money | input binding | `Shift+T` | at once | available | Collects the passenger's money. |
| `controls.mouse_driving` | Drive with the mouse | on / off | `true` | at once | available | The mouse wheel press switches mouse driving: the cursor's height is throttle (upper half) and brake (lower half), its width is the steering. A right click frees the mouse until the next right click. Applies at once. |
| `controls.drive.parking_brake` | Parking brake | input binding | `Period` | at once | available | Applies or releases the parking brake. |
| `controls.drive.refuel` | Refuel | input binding | `F12` | at once | available | Fills the fuel tank or battery of the vehicle. |
| `controls.drive.tempomat` | Cruise control | input binding | `K` | at once | available | Bus: holds the current speed from 20 km/h (K by default). |
| `controls.drive.lane_assist` | Lane assist | input binding | `I` | at once | available | Bus: toggles the hint-only lane-keeping assistant (I by default). |
| `controls.drive.rail_forward` | Rail: forward | input binding | `W` | at once | available | Rail vehicles: drive forward (the cab's direction switch; a tram's reverse-drive switch off). |
| `controls.drive.rail_reverse` | Rail: reverse | input binding | `S` | at once | available | Rail vehicles: drive backwards (a standing tram only). |
| `controls.drive.rail_lever_up` | Rail: power lever up | input binding | `Q` | at once | available | Rail vehicles: moves the power lever towards traction while held; it stays where it is left. |
| `controls.drive.rail_lever_down` | Rail: power lever down | input binding | `Z` | at once | available | Rail vehicles: moves the power lever towards braking while held; it stays where it is left. Y on a German keyboard. |
| `controls.drive.rail_lever_zero` | Rail: lever to zero | input binding | `X` | at once | available | Rail vehicles: puts the power lever back to zero at once. |
| `controls.drive.rail_switch_toggle` | Rail: toggle the points | input binding | `G` | at once | available | Rail vehicles: switches the points ahead to their next way (straight, left, right); only when points are within 150 m. |
| `controls.drive.rail_switch_cab` | Rail: switch the cab | input binding | `F3` | at once | available | Rail vehicles with a cab at each end (a tram's heads A and B) or a traction of several trains: hands the controls and the cockpit view to the next cab. |
| `controls.drive.rail_branch_left` | Rail: points left | input binding | `ArrowLeft` | at once | available | Rail vehicles: takes the left branch at the next point. |
| `controls.drive.rail_branch_straight` | Rail: points straight | input binding | `ArrowUp` | at once | available | Rail vehicles: stays on the straight track at the next point. |
| `controls.drive.rail_branch_right` | Rail: points right | input binding | `ArrowRight` | at once | available | Rail vehicles: takes the right branch at the next point. |
| `controls.map.minimap_toggle` | Mini map on or off | input binding | `F7` | at once | available | Shows or hides the mini map. |
| `controls.map.minimap_rotate` | Mini map: north up or heading up | input binding | `Shift+F7` | at once | available | Switches the mini map between north up and heading up. |
| `controls.map.minimap_speed_zoom` | Mini map: speed zoom | input binding | `Ctrl+F7` | at once | available | Switches the zoom that follows the speed on or off. |
| `controls.map.minimap_zoom_in` | Mini map: zoom in | input binding | `Equal` | at once | available | One zoom step closer (the numpad + always zooms in). |
| `controls.map.minimap_zoom_out` | Mini map: zoom out | input binding | `Minus` | at once | available | One zoom step further away (the numpad - always zooms out). |
| `controls.map.full_map` | Full-size map | input binding | `F6` | at once | available | Opens and closes the full-size map. |
| `controls.camera.door_camera` | Door camera: next door | input binding | `F4` | at once | available | Cycles the door camera through the doors. |
| `controls.pad.throttle` | Throttle on a gamepad or wheel | text | `RightZ` | at once | available | The axis of the throttle pedal, for example RightZ. A minus in front inverts it; an empty value unbinds it. Applies at once. |
| `controls.pad.brake` | Brake on a gamepad or wheel | text | `LeftZ` | at once | available | The axis of the service brake pedal, for example LeftZ. A minus in front inverts it; an empty value unbinds it. Applies at once. |
| `controls.ui.help` | Help | input binding | `F1` | at once | available | Opens the help. |
| `controls.pad.steering` | Steering on a gamepad or wheel | text | `LeftStickX` | at once | available | The axis of the steering wheel, for example LeftStickX. A minus in front inverts it; an empty value unbinds it. Applies at once. |
| `controls.ui.theme` | Switch light and dark theme | input binding | `F2` | at once | available | Switches between the dark and the light theme. |
| `controls.pad.parking_brake` | Parking brake on a gamepad | text | `West` | at once | available | The button that switches the parking brake, for example West. An empty value unbinds it. Applies at once. |
| `controls.ui.quick_save` | Quick save | input binding | `F5` | at once | available | Saves the quick slot. |
| `controls.ui.quick_load` | Quick load | input binding | `F9` | at once | available | Loads the quick slot. |
| `controls.ui.switch_vehicle` | Next vehicle | input binding | `F8` | at once | available | Switches to the next vehicle of the session. |
| `controls.ui.switch_vehicle_prev` | Previous vehicle | input binding | `Shift+F8` | at once | available | Switches to the previous vehicle of the session. |
| `controls.ui.developer_panel` | Developer panel | input binding | `F10` | at once | available | Shows or hides the developer panel. |
| `controls.ui.developer_panel_detail` | Developer panel detail | input binding | `Shift+F10` | at once | available | Switches the developer panel between the short page (frame rate, position, road, bus stop, traffic) and the detailed page (adds loading statistics and vehicle dynamics). |
| `controls.ui.spatial_zone_overlay` | Spatial zone overlay | input binding | `Shift+F12` | at once | available | Draws the zones (tunnels) of the loaded tiles and the membership of the tracked subjects, for debugging. |
| `controls.drive.throttle` | Throttle | input binding | `W` | at once | available | Bus: the throttle pedal (W by default). |
| `controls.drive.throttle_alt` | Throttle, second key | input binding | `ArrowUp` | at once | available | Bus: the second key of the throttle pedal (the up arrow by default); also moves up a row in the viewpoint editor. |
| `controls.drive.brake` | Service brake | input binding | `S` | at once | available | Bus: the service brake pedal (S by default). |
| `controls.drive.brake_alt` | Service brake, second key | input binding | `ArrowDown` | at once | available | Bus: the second key of the brake pedal (the down arrow by default); also moves down a row in the viewpoint editor. |
| `controls.drive.steer_left` | Steer left | input binding | `ArrowLeft` | at once | available | Bus: turns the steering wheel to the left; adjusts the value left in the viewpoint editor. |
| `controls.drive.steer_right` | Steer right | input binding | `ArrowRight` | at once | available | Bus: turns the steering wheel to the right; adjusts the value right in the viewpoint editor. |
| `controls.drive.gear_drive` | Gear: drive | input binding | `D` | at once | available | Bus: selects drive (D by default). |
| `controls.drive.gear_neutral` | Gear: neutral | input binding | `N` | at once | available | Bus: selects neutral (N by default). |
| `controls.drive.gear_reverse` | Gear: reverse | input binding | `R` | at once | available | Bus: selects reverse (R by default). |
| `controls.drive.pause` | Pause the simulation | input binding | `P` | at once | available | Pauses and resumes the simulation (virtual time); the camera and the HUD keep running. |
| `controls.camera.camera_previous` | Camera: previous mode | input binding | `0` | at once | available | Switches back to the camera mode used before. |
| `controls.camera.camera_ego` | Camera: ego perspective | input binding | `1` | at once | available | Switches to the ego perspective (needs a player human). |
| `controls.camera.camera_cockpit` | Camera: cockpit | input binding | `2` | at once | available | Switches to the cockpit view of the driver. |
| `controls.camera.camera_external` | Camera: external | input binding | `3` | at once | available | Switches to the external chase view. |
| `controls.camera.camera_passenger` | Camera: passenger | input binding | `4` | at once | available | Switches to the passenger views (when available). |
| `controls.camera.camera_free` | Camera: free roam | input binding | `5` | at once | available | Switches to the free camera. |
| `controls.camera.camera_reset` | Camera: reset the view | input binding | `Shift+Space` | at once | available | Resets the current view to its default, without changing the mode. |
| `controls.camera.camera_view_prev` | Camera: previous driver view | input binding | `PageUp` | at once | available | Shows the previous driver view of the cockpit or passenger view (wraps around). |
| `controls.camera.camera_view_next` | Camera: next driver view | input binding | `PageDown` | at once | available | Shows the next driver view of the cockpit or passenger view (wraps around). |
| `controls.camera.viewpoint_open` | Viewpoint editor: open | input binding | `Shift+Tab` | at once | available | Opens the viewpoint editor in the driver's view. |
| `controls.camera.viewpoint_save` | Viewpoint editor: save | input binding | `Enter` | at once | available | Saves the viewpoint being edited (Esc cancels). |
| `controls.camera.viewpoint_scope` | Viewpoint editor: this model only | input binding | `Ctrl+M` | at once | available | Switches the saved viewpoint between this vehicle model and all vehicles. |
| `controls.camera.viewpoint_reset` | Viewpoint editor: reset | input binding | `Home` | at once | available | Resets the viewpoint being edited to the vehicle's view. |
| `controls.rail.battery` | Battery switch (trams, trains) | input binding | `E` | at once | available | Switches the battery on or off. Hold to press the switch; the interior lights need the battery. (Tram, Bahn) |
| `controls.rail.engine_start` | Start engine (trams, trains) | input binding | `M` | at once | available | Starts the engine (hold until it runs). Needs the battery on. (Tram, Bahn) |
| `controls.rail.lights` | Headlights (trams, trains) | input binding | `L` | at once | available | Steps the light switch: off, side lights, dipped beam. (Tram, Bahn) |
| `controls.rail.parking_light` | Parking lights (trams, trains) | input binding | `Shift+L` | at once | available | Turns the parking lights on or off. (Tram, Bahn) |
| `controls.rail.high_beam` | High beam (trams, trains) | input binding | `F` | at once | available | Turns the high beam on or off. (Tram, Bahn) |
| `controls.rail.fog_rear` | Rear fog light (trams, trains) | input binding | `Ctrl+F` | at once | available | Turns the rear fog light on or off. (Tram, Bahn) |
| `controls.rail.indicator_left` | Indicator left (trams, trains) | input binding | `Numpad7` | at once | available | Sets the left indicator. (Tram, Bahn) |
| `controls.rail.indicator_right` | Indicator right (trams, trains) | input binding | `Numpad9` | at once | available | Sets the right indicator. (Tram, Bahn) |
| `controls.rail.indicator_off` | Indicators off (trams, trains) | input binding | `NumpadDecimal` | at once | available | Switches the indicators off. (Tram, Bahn) |
| `controls.rail.hazard` | Hazard lights (trams, trains) | input binding | `B` | at once | available | Turns the hazard lights on or off. (Tram, Bahn) |
| `controls.rail.horn` | Horn (trams, trains) | input binding | `H` | at once | available | Sounds the horn while held. (Tram, Bahn) |
| `controls.rail.wiper` | Wipers (trams, trains) | input binding | `Ctrl+W` | at once | available | Steps the wiper mode up. Not bound by default: W is the throttle. (Tram, Bahn) |
| `controls.rail.door_clearance` | Door clearance (trams, trains) | input binding | `NumpadSubtract` | at once | available | Releases or locks the doors for the passengers (buses and trams). (Tram, Bahn) |
| `controls.rail.cabin_light` | Cabin light (trams, trains) | input binding | `Ctrl+L` | at once | available | Turns the cab light on or off (buses and trams). A bus's three-position switch is stepped to on, or back to off. (Tram, Bahn) |
| `controls.rail.interior_driver` | Driver's light (trams, trains) | input binding | `6` | at once | available | Turns the driver's cab light on or off. (Tram, Bahn) |
| `controls.rail.interior_lower_right` | Interior light, lower right (trams, trains) | input binding | `7` | at once | available | Turns this interior light group on or off. (Tram, Bahn) |
| `controls.rail.interior_upper` | Interior light, upper deck (trams, trains) | input binding | `8` | at once | available | Turns the upper deck lights on or off. (Tram, Bahn) |
| `controls.rail.interior_lower` | Interior light, lower deck (trams, trains) | input binding | `9` | at once | available | Turns the lower deck lights on or off. (Tram, Bahn) |
| `controls.rail.ticket` | Hand over ticket (trams, trains) | input binding | `T` | at once | available | Hands the passenger a ticket. (Tram, Bahn) |
| `controls.rail.ticket_change` | Ticket with change (trams, trains) | input binding | `Ctrl+T` | at once | available | Hands over a ticket with change. (Tram, Bahn) |
| `controls.rail.ticket_take` | Collect money (trams, trains) | input binding | `Shift+T` | at once | available | Collects the passenger's money. (Tram, Bahn) |
| `controls.reset.all` | Reset: all key bindings | action (no stored value) | - | at once | available | Puts all key bindings back to their defaults. |
| `controls.reset.vehicle` | Reset: vehicle keys | action (no stored value) | - | at once | available | Puts vehicle keys back to their defaults. |
| `controls.reset.rail` | Reset: tram and train keys | action (no stored value) | - | at once | available | Puts the keys of trams and trains back to their defaults. |
| `controls.reset.drive` | Reset: driving keys | action (no stored value) | - | at once | available | Puts driving keys back to their defaults. |
| `controls.reset.camera` | Reset: camera keys | action (no stored value) | - | at once | available | Puts camera keys back to their defaults. |
| `controls.reset.map` | Reset: map keys | action (no stored value) | - | at once | available | Puts map keys back to their defaults. |
| `controls.reset.ui` | Reset: interface keys | action (no stored value) | - | at once | available | Puts interface keys back to their defaults. |

## Interface

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `theme_mode` | Theme | `dark`, `light`, `system`, `auto` | `dark` | at once | available | Dark is the default. Auto switches by the clock, System follows your desktop. |
| `auto_light_from` | Light theme from | time `HH:MM` | `07:00` | at once | available | Time of day the light theme starts in Auto mode (HH:MM). |
| `auto_dark_from` | Dark theme from | time `HH:MM` | `19:00` | at once | available | Time of day the dark theme starts in Auto mode (HH:MM). |
| `high_contrast` | High contrast | on / off | `false` | at once | available | Stronger colours and outlines. Overrides the theme and is never switched automatically. |
| `active_theme` | Accent colour | `Default`, `Amber`, `Violet`, `Emerald`, `Teal` | `Default` | at once | available | The colour of selections and primary buttons. |
| `theme_file` | Theme file | text | - | at once | available | Name of a theme file in the themes folder of your configuration folder; empty uses the built-in theme. |
| `ui_scale` | Interface size | whole number 75 to 200 | `100` | at once | available | Scales text and controls, in percent. |
| `ui_font` | Interface font | text | - | at once | available | A font family for all text; empty uses Noto Sans. Every font installed on this computer is listed, and so are the files you put in the fonts folder of your configuration folder (.ttf, .otf; after a restart). |
| `ui_font_size` | Text size | whole number 12 to 24 | `14` | at once | available | The size of body text, 12 to 24 px; every other text size follows it, none goes below 12 px. |
| `density` | Density | `comfortable`, `compact`, `dense` | `comfortable` | at once | available | How much space the interface leaves between elements. |
| `reduced_motion` | Reduce motion | on / off | `false` | at once | available | Transitions and animations become instant. |
| `interface.language` | Language | language tag (`en`, `de`, or an installed pack such as `fr`; see `l10n.languages`) | `en` | at once | available | The language of menus and messages. Content from OMSI keeps its own language. |
| `interface.language_reload` | Reload languages | action (no stored value) | - | at once | available | Look in the language folder again, so a pack you added or edited shows up without restarting. |
| `interface.units` | Units | `kmh`, `mph` | `kmh` | at once | available | Speeds are shown in kilometres or miles per hour. |
| `interface.hud_hints` | Show hints | on / off | `true` | at once | available | Short tips next to controls and in the cab. |
| `hud.speed` | Speed | on / off | `true` | at once | available | Show the speed readout. |
| `hud.gear` | Gear | on / off | `true` | at once | available | Show the selected gear. |
| `hud.rpm` | Engine speed | on / off | `true` | at once | available | Show the engine speed when the simulation provides it. |
| `hud.parking_brake` | Parking brake lamp | on / off | `true` | at once | available | Show the parking brake state. |
| `hud.rail_direction` | Rail direction | on / off | `true` | at once | available | Show the selected direction of travel of a tram. |
| `hud.rail_lever` | Rail power lever | on / off | `true` | at once | available | Show the position of a tram's power lever in percent (plus: traction, minus: braking). |
| `hud.session_info` | Map and entry point | on / off | `true` | at once | available | Show where the drive takes place; it fades after a few seconds. |
| `hud.clock` | Clock and weather | on / off | `true` | at once | available | Show the session clock and the weather; it fades after a few seconds. |
| `hud.camera_label` | Camera name | on / off | `true` | at once | available | Show the name of the camera for a moment after you change it. |
| `hud.minimap` | Mini map | on / off | `true` | at once | available | Show the map of the roads around you in the bottom right corner (F7). |
| `hud.minimap_zoom` | Mini map scale | `100`, `200`, `500`, `1000` | `200` | at once | available | How far the mini map looks around you. The + and - keys change it while driving. |
| `hud.minimap_zoom_mode` | Mini map zoom | `speed`, `fixed` | `speed` | at once | available | With speed zoom the map shows a small area when you are slow or stopped and the scale above when you are fast (Ctrl+F7). Fixed keeps the scale. |
| `hud.minimap_orientation` | Mini map direction | `heading`, `north` | `heading` | at once | available | Heading up turns the map with you; north up keeps north at the top (Shift+F7). |

## Gameplay

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `gameplay.traffic` | Road traffic | whole number 0 to 1000 | `150` | at once | available | Baseline of AI vehicles driving around you when the map's traffic factor is 1 (0 for none). The map's own factor for the time of day and the roads' densities are applied to it; the roads can only hold so many. Applies to the next drive. |
| `gameplay.parked` | Parked vehicles | whole number 0 to 100 | `100` | at once | available | Share of the map's parking bays that hold a parked vehicle, in percent (0 for none). Applies to the next drive. |
| `gameplay.pedestrians` | Pedestrians | whole number 0 to 1000 | `120` | at once | available | Baseline of people walking around you when the map's passenger factor is 1 (0 for none). The map's factor for the time of day is applied to it; the paths can only hold so many. Applies to the next drive. |
| `gameplay.passengers` | Passengers | on / off | `true` | at once | available | People wait at bus stops, board your vehicle through its open doors, buy or stamp tickets, take a seat or stand, and get off. Off: nobody boards. |
| `gameplay.passenger_rate` | Passengers per hour | whole number 0 to 1000 | `120` | at once | available | Baseline of people who come to a stop per hour when the map's passenger factor is 1. The map's factor for the time of day is applied to it; people gather at a stop while no vehicle serves it, so a high value and a long wait fill a vehicle (seats first, then standing room). 0 for nobody. |
| `gameplay.time_scale` | Time scale | number 0 to 60 | `1` | at once | not available yet (M-0064) | Runs the session clock faster than real time. |
| `gameplay.autosave_minutes` | Autosave | whole number 0 to 60 | `0` | at once | available | Saves the drive to the autosave slot every this many minutes of play. 0 turns it off. |
| `gameplay.load_all_tiles` | Load all tiles on start | on / off | `false` | at once | available | Loads every tile of the map while the drive loads and keeps them all in memory. Loading takes longer and uses more memory, so large maps may need a strong machine. Applies to the next drive; switching it during a drive loads the rest in the background. |
| `gameplay.tile_radius` | Tile radius | whole number 0 to 16 | `0` | at once | available | Tiles kept loaded around the one you are on: 1 is 3 x 3, 2 is 5 x 5. 0 chooses automatically for this computer. Unused while all tiles are loaded. |
| `camera.door_overlay` | Door camera | on / off | `false` | at once | available | Shows the view from a door in the corner of the screen while the door opens or when you press F4 (F4 again: next door, then off). |
| `gameplay.passenger_weight` | Passenger weight | on / off | `true` | at once | available | People on board add their mass to the vehicle: a full bus accelerates slower and brakes later. Off: the vehicle always moves its curb mass. |
| `gameplay.passenger_mass_kg` | Average passenger mass | whole number 40 to 120 | `75` | at once | available | Mass of one passenger in kilograms when passenger weight is on. |
| `gameplay.abs` | Anti-lock braking (ABS) | on / off | `false` | at once | available | Releases the brake of a wheel that locks while the vehicle's scripts drive the brakes. Off: the wheels lock as the brake force commands. |
| `gameplay.asr` | Traction control (ASR) | on / off | `false` | at once | available | Cuts the drive torque while a driven wheel spins while the vehicle's scripts drive the wheels. Off: the wheels spin as the torque commands. |

## Vehicle

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `vehicle.setup` | Vehicle set-up | number 0 to 1 | `0.75` | at once | available | How far the vehicle is prepared when a drive begins: 0 nothing is started, 0.25 electrics on, 0.5 ignition in the drive position, 0.75 engine running, 1 ready to drive (parking brake released). Applies to the next vehicle; raising it also continues a vehicle that has not got that far. |
| `vehicle.fuel` | Fuel | number 0 to 1 | `0.6` | at once | available | Fuel in the tank at the start, as a share of the tank (0 empty, 1 full). Applies to the next vehicle. |
| `vehicle.start_lights` | Lights at the start | `off`, `parking`, `dipped` | `off` | at once | available | The lights that are switched on once the electrics are on. Applies to the next vehicle. |
| `vehicle.fuel_mode` | Fuel and battery | `off`, `realistic`, `accelerated` | `realistic` | at once | available | How fast the fuel or battery charge is used up while driving: Off keeps the level and never cuts the engine, Realistic burns at the model's rates, Accelerated burns ten times as fast. At empty the engine loses its torque; refuel to drive on. Applies at once. |
| `vehicle.breakdowns` | Breakdowns | `off`, `on` | `off` | at once | available | Whether the electrics of your vehicle can fail while you drive. A failure takes the main busbar down (lights, doors, starter) until the vehicle is stopped and repaired. Off: no failures. Applies at once. |

## Content

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `omsi_path` | OMSI 2 folder | path | - | after restart | available | The folder your OMSI 2 is installed in. Maps and vehicles are read from here, never changed. |
| `discovery_interval_days` | Look for new content every | whole number 1 to 90 | `1` | at once | available | Days between automatic scans of the OMSI folder at start-up. |
| `content.rescan` | Scan now | action (no stored value) | - | at once | available | Looks for new or changed maps and vehicles in the background. |
| `recent_map_path` | Last map | path | - | at once | internal | The map you drove last. |

## Advanced

| Key | Name | Values | Default | Applies | Status | Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `advanced.developer_panel` | Developer panel | on / off | `false` | at once | available | Shows statistics and debug information in the drive view (key F10). |
| `advanced.log_level` | Log detail | `error`, `warn`, `info`, `debug` | `info` | at once | available | How much the game writes to its log file. More detail helps with bug reports. |
| `advanced.hardware_redetect` | Detect hardware again | action (no stored value) | - | at once | available | Looks at your computer again and stores the result in a file on this computer. Nothing is sent anywhere. |
| `advanced.hardware_delete` | Delete stored hardware profile | action (no stored value) | - | at once | available | Removes the file with the detected hardware from this computer. |
| `advanced.hardware_allow_reports` | Allow including the hardware profile in reports | on / off | `false` | at once | available | When on, a bug report you save also lists the hardware shown below. You can read it in the report file before you share it. Off by default. |
| `advanced.trace_scene` | Scene trace | `off`, `summary`, `full` | `off` | at once | available | Developer tool: records which mesh file is placed where (tile, position, decode quality) in a file next to the logs. Summary keeps counts and problems, Full keeps everything. Takes effect for the next map load. Costs nothing when off. |
| `advanced.trace_overlay` | Scene trace overlay | on / off | `false` | at once | available | Developer tool: draws a box around every traced object near the camera, coloured by decode quality (red = failed, orange = unreliable, yellow = decoded). Needs the scene trace. |
| `advanced.streaming_budget_ms` | Tile streaming budget | whole number 0 to 50 | `8` | at once | available | Milliseconds per frame that loading new map tiles may use while driving. A small value keeps the frame rate steady and fills in a tile over a few frames; a large one loads faster but can stutter; 0 builds one whole tile per frame as before. |
| `streaming.mode` | Streaming regime | `auto`, `tile`, `object` | `auto` | at once | available | Which map tiles load first. Auto loads whole tiles ahead of the car at speed and fills in the objects nearest the car first when it is slow; Tile and Object force one of the two. |
