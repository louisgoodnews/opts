# Electric Drive

| Metadata | Value |
| :--- | :--- |
| **Status** | Slices 1 and 2 (2027-01-02): the model, and its wiring into `VehicleSimulation` with headless tests. No vehicle file states its data yet, and no game run has been made |
| **Code** | `opts-sim-powertrain` ([crate page](../../crates/opts-sim-powertrain.md)); `opts_sim::vehicle::electric`, `vehicle/step/drive.rs`, `vehicle/step/electric.rs` |
| **Decision** | [0102](../../decisions/0102-electric-drive-first-hybrid-bus.md), [OPTS-363](../../planning/issues/epics/OPTS-363-epic-electric-drive-of-the-first-hybrid-bus.md) |

The electric drive of a vehicle that states its data: a traction battery, an inverter and a permanent-magnet motor that
is geared to the wheels without a clutch. OMSI vehicles keep the drive of their scripts. The store that drains with the
throttle is a different model ([Fuel and Battery](fuel-battery.md)).

**Signs:** torque and speed are positive forwards; power and current are positive when they leave the battery. SI units,
`f64`.

## 1. Equations

`p` pole pairs, `psi` flux linkage, `L` inductance, `R` resistance, `w` motor speed, `we = p * |w|`.

| Part | Equation |
| :--- | :--- |
| Torque | `T = 1.5 * p * psi * iq` |
| Current limit | `id^2 + iq^2 <= Imax^2` |
| Voltage limit | `(L*iq)^2 + (L*id + psi)^2 <= F^2` with `F = Udc / (sqrt(3) * we)` |
| Lag | `T += (Tlim - T) * dt / (tau + dt)` |
| Copper loss | `1.5 * R * (id^2 + iq^2)` |
| Iron and friction loss | `k * w^2` |
| Inverter loss | fixed part plus a part per ampere of `sqrt(id^2 + iq^2)` |
| Battery current | `I = 2P / (U + sqrt(U^2 - 4*R0*P))` with `U = Uoc - Upol` |
| Charge | `d(soc)/dt = -m * I / Q`, `m` from the consumption mode |
| Polarisation | `Upol += (I*R1 - Upol) * dt / (tau1 + dt)` |

`Udc` is the terminal voltage of the last step. The largest `iq` has three cases:

1. `(L*Imax)^2 + psi^2 <= F^2`: `iq = Imax` (constant torque).
2. Both limits: `id = (F^2 - psi^2 - (L*Imax)^2) / (2*L*psi)`, `iq = sqrt(Imax^2 - id^2)` (field weakening).
3. Voltage limit alone, when `(psi/L)^2 + (F/L)^2 <= Imax^2`: `id = -psi/L`, `iq = F/L`.

Without a solution the motor is too fast for the voltage, and the inverter blocks.

## 2. Limits

- **Battery:** the current is limited by the cells, by the lowest and highest terminal voltage and by the charge window;
  one step never passes the edge of the window. Empty gives no power, full takes none.
- **Driving:** the torque is reduced until the battery can supply it together with the auxiliaries. If zero torque is not
  enough, the auxiliaries are shed. If the losses alone are too much, the inverter blocks and the shaft carries the
  iron and friction loss as drag.
- **Braking:** the most brake torque is the smallest of the motor limit, a linear fade to zero below `fade_speed`, the
  torque that returns the most energy, and the torque whose power battery and auxiliaries can take.
- **ASR** scales the drive torque before the battery pays for it. **ABS** switches regeneration off.
- Each search has a fixed number of steps, so the same inputs give the same bits.

The output `limit` names the active one.

## 3. Brake demand

The motor brakes lightly when the accelerator is released and up to its limit on the pedal. `BrakeSpec::split` takes the
larger of the two demands, gives the motor what it can take and the service brake the rest of the **pedal** demand. The
release part is never replaced by the service brake.

The host must set `braking` for a brake demand. A signed demand alone cannot tell braking from driving against a
roll-back on a hill: the first fades out at standstill, the second needs the full torque.

## 4. Consumption modes

| Mode | Change of charge | Power limits |
| :--- | :--- | :--- |
| *Off* | none | as usual, also for a battery that is already empty or full |
| *Realistic* | follows the current | as usual |
| *Accelerated* | 10 times as fast, in both directions | as usual |

Both balances below use the unscaled current.

## 5. Energy balance

Every step satisfies these within 1e-6 of the power turned over:

- DC link: `Pbattery + Pgenerator = T*w + Pcopper + Piron + Pinverter + Paux + Presistor`
- Battery: `Uoc * I = Pbattery + R0 * I^2 + Upol * I`

`Paux` is the power the auxiliaries received and `Pgenerator` the accepted part. `Presistor` is zero until slice 5. The
gear loss lies outside the DC link.

## 6. First data set

`first_bus()` describes a fictional 12 m bus. **Every number in it is an OPTS assumption, not data of a real bus.** The
main values are in decision 0102. These were added with slice 1, also as assumptions:

| Parameter | Value |
| :--- | :--- |
| Cell voltage at charge 0 / 0.1 / 0.2 / 0.4 / 0.6 / 0.8 / 1 | 3.00 / 3.45 / 3.55 / 3.65 / 3.76 / 3.92 / 4.15 V |
| Polarisation | 0.05 ohm, 30 s |
| Terminal voltage | 504 to 756 V |
| Charge window | 0.10 to 0.95 |
| Inverter loss | 300 W plus 5 W/A |
| Iron and friction loss | 0.02 W s2 |
| Rotor inertia | 0.5 kg m2 |
| Release braking | 15 % of the peak motor torque |
| Full pedal | 4,500 Nm at the motor shaft |
| Brake fade | below 10 rad/s motor speed |

## 7. In the vehicle

`VehicleSimulation::electric` holds the drive, or `None`. Each step has one source of wheel torque, the first that exists:
the scripts' drive (`script_drive`), the electric drive, the built-in drivetrain. With the electric drive the built-in
drivetrain only gives the resistances and the parking brake; its engine and retarder do nothing.

- **Selector:** *Drive* and the fixed gears drive forwards, *Reverse* backwards. In *Neutral* the motor gives no torque
  and does not brake. The brake pedal overrides the accelerator.
- **Zero throttle:** the cut of the scripts' torque (OPTS-151) does not apply, so the release brake works. The vehicle
  does not creep, because the motor gives no torque at standstill without the accelerator.
- **Blending:** the friction part of `BrakeSpec::split` goes through the gear like the motor's brake torque and becomes
  a pressure of the service brake, which keeps its build-up and release times. The motor part follows within 0.05 s.
- **ASR** uses the slip in the direction of the drive, so it also works in reverse, and it acts before the drive step.
  **ABS:** while it holds back any wheel, the motor does not brake and the service brake takes the whole pedal.
- **Wheels:** the motor speed is the mean of the head's driven wheels. The rotor inertia is added to them in equal parts.
  If only a following unit is driven, the rolling speed counts and the rotor inertia is left out.
- **Charge:** the fuel model shows the share of the charge window, 0 at its lower and 1 at its upper edge.
- **Save:** a serialised `VehicleSimulation` continues with the same bits. The save file of the game carries the fuel
  model only, so there the charge comes back, and the polarisation voltage starts again from the value of the new vehicle.

## 8. Not yet done

Heat (slice 1b), scripts (slice 3), display (slice 4), generator and brake resistor (slice 5). Of slice 2: the data of the
drive in a vehicle file, and the game run (driving feel, pedal feel, frame cost); see OPTS-363.
