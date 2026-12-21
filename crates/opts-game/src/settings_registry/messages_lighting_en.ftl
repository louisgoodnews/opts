# Lighting quality (graphics page section, the automatic mode and the Environment page row).

set-light-section = Lighting quality
set-light-section-note = Light shafts, light cones, mirrors, reflections and bloom. In automatic mode OPTS lowers these in steps when the frame rate drops and raises them again when there is room.
set-light-auto-note = Automatic, level { $level } ({ $name }): the controls below show what is applied right now. Choose custom to set them yourself.
set-light-auto-disabled = Automatic mode decides this. Switch the lighting quality mode to custom to change it.
set-light-level-0 = full
set-light-level-1 = fewer cones
set-light-level-2 = headlights only
set-light-level-3 = cones off
set-light-level-4 = sun rays only
set-light-level-5 = volumetrics off

set-light-mode = Lighting quality mode
set-light-mode-desc = Automatic: OPTS picks the lighting level from the measured frame time. Custom: you choose every effect yourself and nothing changes by itself. Switching to custom keeps the level reached as the starting values; switching back to automatic starts again at the fullest level.
set-opt-lightmode-automatic = Automatic
set-opt-lightmode-custom = Custom

set-light-shafts = Sun rays
set-light-shafts-desc = Light shafts through the air (volumetric fog). The quality is the number of steps per ray: low 8, medium 16, high 32, ultra 64. Off draws none and costs nothing.
set-opt-shafts-off = Off
set-opt-shafts-low = Low (8)
set-opt-shafts-medium = Medium (16)
set-opt-shafts-high = High (32)
set-opt-shafts-ultra = Ultra (64)

set-light-night-shafts = Rays at night
set-light-night-shafts-desc = Also draws light shafts at night, lit by the moon. Costs more at night because of the many lamps.
set-light-lantern-cones = Cones of street lamps
set-light-lantern-cones-desc = Visible cones of light below street lamps and other lanterns.
set-light-headlight-cones = Cones of headlights
set-light-headlight-cones-desc = Visible cones of light in front of vehicle headlights.
set-light-cone-cap = Most light cones
set-light-cone-cap-desc = How many light cones are drawn at most at the same time, from 0 to 96. The nearest ones are kept.
set-light-cone-depth-fade = Soft cone edges
set-light-cone-depth-fade-desc = Cones fade out where they meet walls and the ground instead of cutting through them. Needs an extra depth pass and costs frame time.
set-mirror-count = Mirrors
set-mirror-count-desc = How many mirror pictures are rendered per update, 0 to 2. Every mirror in view shows a live picture; when more mirrors are in view they take turns. Each picture renders the scene again. 0 shows the vehicle's fixed mirror picture.
set-mirror-rate = Mirror update rate
set-mirror-rate-desc = How often the mirror pictures are updated: every frame, every 2nd or every 4th frame. Less often is cheaper.
set-opt-mirror-rate-1 = Every frame
set-opt-mirror-rate-2 = Every 2nd frame
set-opt-mirror-rate-4 = Every 4th frame
set-glass-reflections = Sky in glass
set-glass-reflections-desc = Windows and other glass reflect the sky.
set-bloom = Bloom
set-bloom-desc = A soft glow around very bright lights. It needs HDR rendering: with HDR off, no bloom is drawn.
set-opt-bloom-off = Off
set-opt-bloom-low = Low
set-opt-bloom-natural = Natural
set-opt-bloom-high = High
set-light-governor-fps = Governor target frame rate
set-light-governor-fps-desc = The frame rate the automatic lighting quality tries to keep. Without vsync it is the deadline; with vsync the deadline is your display's refresh interval, or this rate if that is lower. Frames that miss it by a wide margin make the quality step down; with no missed frames for a while it steps up again.
set-light-governor-disabled = Automatic mode only. Switch the lighting quality mode to automatic to change it.

env-light-quality = Lighting quality
env-light-automatic = Automatic (level { $level }: { $name })
env-light-custom = Custom

set-overlays = Window and body overlays
set-overlays-desc = Dirt, rain on the windows and condensation on vehicles. Off draws none of them and costs nothing. Simple draws the window overlays only. Full draws both. A raised setting applies to vehicles loaded from then on.
set-opt-overlays-off = Off
set-opt-overlays-simple = Simple (windows)
set-opt-overlays-full = Full

set-exhaust = Engine exhaust
set-exhaust-desc = The exhaust plume of the vehicle you drive: puffs from the back of the engine on a cold start and under heavy throttle. Off draws none and costs nothing. On draws the plume, within the cap below.
set-opt-exhaust-off = Off
set-opt-exhaust-on = On
set-exhaust-particles = Most exhaust puffs
set-exhaust-particles-desc = How many exhaust puffs may be alive at the same time, from 4 to 48. The emitter waits when the cap is reached, so a lower value costs less and shows a thinner plume.
set-aa = Anti-aliasing
set-aa-desc = Smooths jagged edges. Off draws the raw edges, MSAA 4x multisamples them, SMAA smooths them after drawing (no multisampling).
set-opt-aa-off = Off
set-opt-aa-msaa4 = MSAA 4x
set-opt-aa-smaa = SMAA
set-ao = Ambient occlusion
set-ao-desc = Darkens creases and contact areas, such as under the bus and in the cabin. Needs anti-aliasing Off or SMAA; with MSAA 4x it has no effect.
set-opt-ao-off = Off
set-opt-ao-on = On
set-material-model = Material model
set-material-model-desc = How OMSI materials map to shine and reflection. Legacy keeps the look of earlier builds; Audited makes materials without a specular colour matte. Applies at the next map load.
set-opt-matmodel-legacy = Legacy
set-opt-matmodel-audited = Audited
