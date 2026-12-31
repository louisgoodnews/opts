# Anima 4: Time and Rules

Part 4 of the [language specification](README.md). Draft, edition `2027`. It builds on [part 1](01-types-and-objects.md).

---

## 4.1 Waiting

A `sequence` is a function that may take time. Its lines run one after another, and `wait` stands between them like any other line. There is no `async` and no `await` in front of the calls.

```text
sequence boot() {
    self.display.show(Logo)
    wait 2 s
    self.display.show(SelfTest)
    wait 5 s
    self.display.show(FareTable)
    wait 1 s
    self.unlock()
}
```

- A sequence that calls another one waits until it is finished.
- `wait` counts **simulation time**: it stops in a pause and runs faster in time lapse.
- `wait until door.is_closed()` waits for a condition. `within 6 s` behind it reports `Timeout` afterwards.
- `all { }` runs its lines at the same time and ends with the last one. `first { }` ends with the first one and cancels the others.
- `wait`, `all`, `first` and the direct call of a sequence are allowed only in a sequence (`A401`). Everywhere else, a sequence is started as an `Async`.

## 4.2 `Async`: something that runs beside

`Async<T>` wraps a sequence, so that it can run while the caller goes on. `T` is what the sequence returns; `Async` alone stands for one that returns nothing.

```text
struct TicketMachine {
    display: Display
    state startup: Optional<Async> = none
    state ready: bool = false
}

impl mut TicketMachine {
    mut fn power_on() {
        let startup = new Async(self.boot)      // prepared, does not run yet
        startup.execute()                       // runs from now on
        self.startup = give startup
    }

    mut fn power_off() {
        self.startup = none                     // the owner drops it: it is cancelled
        self.ready = false
        self.display.clear()
    }

    mut fn unlock() { self.ready = true }
}
```

| Method | Effect |
| :--- | :--- |
| `new Async(self.boot)` | prepares it. The function is handed over without brackets, so it does not run yet. Arguments follow with their names: `new Async(self.show, image: Logo)` |
| `.execute()` | starts it and returns at once |
| `.request()` | waits until it is finished and gives its result. Allowed only in a sequence (`A401`) |
| `.is_done()`, `.is_running()` | ask without waiting, allowed everywhere |
| `.cancel()` | stops it at the `wait` where it stands |

The result is dealt with like every other one:

```text
sequence start_shift() {
    let printer = new Async(self.printer.warm_up)
    let network = new Async(self.network.log_in)
    printer.execute()
    network.execute()                         // both run at the same time

    self.display.show(Greeting)

    ask network.request() within 20 s {
        ok       => self.display.show(Online)
        error(e) => self.display.show(Offline)
    }
    try printer.request()
}
```

**Rules**

- Creating and starting are always two steps. Nothing starts by itself.
- `execute` a second time is an error where the compiler can see it (`A402`), and the runtime fault `AlreadyStarted` elsewhere. `request` before `execute` would wait forever and is treated in the same way (`NotStarted`).
- `request` may be called again and gives the same result. A **thing** as the result, such as a ticket, can be fetched only once; afterwards the error is `AlreadyTaken`.
- An `Async` is a thing and has an owner (part 1, section 1.11). When the owner disappears or drops it, it is cancelled. Nothing goes on running that nobody knows about.
- If the sequence can fail and nobody ever calls `request`, the compiler gives a hint, and a real failure goes into the log. It is never lost without a trace.
- `at end { ... }` in a sequence runs in every case: after success, an error or a cancellation. It must not wait (`A403`).

```text
sequence boot() {
    at end { self.fan.stop() }
    self.fan.start()
    wait 2 s
}
```

**What happens inside.** There are no threads. A sequence is a place in the program and its variables; each tick, it goes on until the next `wait`. The order is fixed: by owner, then by start. Therefore

- two runs always give the same result;
- two sequences never change the same value at the same instant, so there are no locks;
- a save in the middle of `wait 5 s` stores how much is left, and loading continues there.

## 4.3 Results

A call that can fail must be dealt with in one of four ways. Otherwise it is an error (`A410`).

| Written | Meaning |
| :--- | :--- |
| `ask x() { ok => ... error(e) => ... }` | deal with each case |
| `x() else 0 bar` | take a replacement |
| `try x()` | pass the error on to my caller; the own signature then has it in `fails` |
| `new Async(x)` | fetch the result later |

```text
ask self.door_2.open() {
    ok                     => self.lamp.off()
    error(b: DoorBlocked)  => self.driver.show("Door 2: {b.by}")
    error(e)               => self.driver.show(e.text())
}
```

- `ok(value)` takes the value out, `ok` alone ignores it.
- `error(name: Type)` treats one kind, `error(Type)` treats it without looking inside, `error(e)` treats the rest. Every possible error must be covered (`A411`). A branch for an error that cannot occur is an error too (`A412`).
- `ask` also works on an `Optional`; the branches are then `some(value)` and `none`.
- As a value, `ask` needs the same type in each branch: `let shown: text = ask tank.read() { ok(p) => "{p}" error(e) => "--" }`.
- Every error has `.text()` for people and `.place()` with file and line.
- `fail` ends the function. What it has changed before stays changed, so check first and change afterwards.

**Errors and faults are different.** An *error* belongs to the world and is declared: a blocked door, an empty printer. A *fault* is a mistake in the script: a division by zero, a list that is too short, a used-up budget. A fault cannot be caught. The changes of the running call, or of a sequence since its last `wait`, are discarded, the sequence is cancelled, and the log and the editor show the place. The thing goes on in the next tick. After three faults within ten seconds, its scripts are switched off until it is loaded again; the rest of the world is not affected.

## 4.4 Handshakes

A handshake is a question to another thing that **decides for itself** and may take its time.

```text
error BusyJunction

trait PriorityRequests {
    question green(for vehicle: Ref<Vehicle>) -> s fails BusyJunction    // the answer: green for how long
}
```

The one who asks:

```text
sequence approach(signal: TrafficLight) {
    ask signal.green(for: Ref(self)) within 20 s {
        ok(duration)        => self.driver.show("Green for {duration}")
        error(BusyJunction) => self.driver.show("No priority")
        error(Timeout)      => self.report(SignalSilent)
        error(Gone)         => self.driver.show("No signal")
    }
}
```

The one who is asked:

```text
impl mut PriorityRequests for TrafficLight {
    on ask green(for vehicle: Ref<Vehicle>) {
        if self.phase.is_green()       { accept 12 s }
        else if self.requests.full()   { refuse BusyJunction }
        else                           { hold }
    }

    mut fn on_green() {
        for request in self.green.waiting() { request.accept(12 s) }
    }
}
```

| Answer | Effect |
| :--- | :--- |
| `accept value` | the question ends with `ok(value)` |
| `refuse Error` | it ends with this error, which must be listed in `fails` (`A186`) |
| `hold` | it stays open; `self.green.waiting()` lists the open ones, each with `.accept()` and `.refuse()` |

- Each path through `on ask` must end with one of the three (`A420`). Silence is therefore always a decision, never an oversight.
- `within` is required for a question (`A421`). The errors `Timeout` and `Gone` (the other one has disappeared) are always possible and must be covered.
- The question arrives in the next tick, the answer in the tick after that. Several questions to one thing arrive in a fixed order, by the name of the one who asks.
- An answer after the end of the waiting time has no effect. `request.is_open()` tells whether somebody is still waiting.
- A question is allowed only in a sequence, or with `new Async(signal.green, for: Ref(self))`.
- **Handing over with a question:** `ask passenger.take(item: give ticket) within 10 s`. Only `accept` moves the thing. After a refusal or a timeout it still belongs to the asker, so a ticket cannot get lost between two people.

## 4.5 Reactions

`on` stands in an `impl mut` and says what happens by itself.

| Written | Runs |
| :--- | :--- |
| `on ask green(...) { }` | when somebody asks (4.4) |
| `on self.printer.printed(ticket) { }` | when a part, or a thing behind a `Ref`, reports this event |
| `on when self.tank.pressure < 5 bar { }` | when the condition **becomes** true, once; again only after it was false |
| `on phase Ready { }` | while a state has this value (4.6) |

An event is declared in the trait or struct and reported with `emit`:

```text
trait TicketPrinter {
    event printed(ticket: Ref<Ticket>)
    event paper_low()
}

mut fn finish() { emit printed(Ref(self.ticket)) }
```

- An event tells and does not wait. Nobody has to listen, and the sender does not learn who did. Whoever needs an answer uses a question.
- Reactions run in the tick after the event, in the order of the events.
- Two reactions of one thing to the same event are an error (`A430`).

## 4.6 State machines

A state machine is a `state` with an `enum`, plus the list of permitted changes.

```text
enum Phase { Off, Booting, Ready, Selling(fare: Money(EUR)), Fault(reason: text) }

struct TicketMachine {
    state phase: Phase = Off moves {
        Off     => Booting
        Booting => Ready, Fault, Off
        Ready   => Selling, Fault, Off
        Selling => Ready, Fault, Off
        Fault   => Off
    }
}

impl mut TicketMachine {
    on phase Booting {
        self.display.show(Logo)
        wait 2 s
        self.display.show(SelfTest)
        wait 5 s
        self.phase = Ready
    }

    on phase Selling(fare) {
        at end { self.display.clear() }
        self.display.show_fare(fare)
        wait 60 s
        self.phase = Ready                  // nobody has paid
    }

    mut fn power_off() { self.phase = Off }
}
```

- `on phase X` is a sequence. It starts in the tick after the state is entered and **is cancelled as soon as the state is left**. `power_off` therefore ends a running start without another line of code. This is usually simpler than an own `Async`.
- `at end` is the place for whatever must happen when leaving.
- A change that `moves` does not list is an error where the compiler can see it (`A440`), and a fault elsewhere.
- Setting the state to the value it already has does nothing. A case with another value inside, such as another fare, counts as leaving and entering.
- A case that no path from the start reaches gives a hint.
- `moves` may be left out. Then every change is allowed.

## 4.7 Rules

`rules` answer one question from many conditions, such as "who goes first". They are a function whose branches have priorities, so that a country or a pack can change one of them without copying the rest.

```text
rules RightOfWay(junction: Junction, approach: Approach) -> Decision {
    rule signal     priority 30 when junction.has_signal() { Follow(junction.signal) }
    rule sign       priority 20 when approach.has_sign()   { Follow(approach.sign) }
    rule from_right priority 10 when always                { YieldTo(approach.right) }
}

rules RightOfWay_Island of RightOfWay {
    rule from_left priority 10 replaces from_right when always { YieldTo(approach.left) }
}

let decision = RightOfWay(junction, approach: north)
```

- The rule with the highest priority whose condition is true gives the answer. The others are not run.
- Two rules of the same priority are an error (`A450`). The order in the file never decides.
- One rule must be `when always`, or the return type an `Optional` (`A451`).
- Conditions and results only read (`A452`). The answer is a value; whoever asked acts on it.
- `of` takes over all rules. It may add rules, replace one with `replaces`, and leave one out with `without sign`. A name that does not exist is an error (`A453`).
- Which version applies is decided by the owner: the map for right of way, for example. Two packs that both want to replace the same rule are an error (`A201`).
- `anima explain` shows for a decision which rules were true and which one won.

## 4.8 Speech

`speech` says when a person talks, how often, and with how much variety.

```text
speech WaitingPassenger(person: Person, bus: Bus) {
    when bus.delay > 5 min, at most once per 4 min, chance 30 % {
        say one_of(late_1, late_2(minutes: bus.delay))
    }
    when weather.rain > 0.5, at most once per 10 min {
        say one_of(rain_1, rain_2)
    }
}
```

- What stands behind `say` are **keys**. The sentences are in the language files of the pack, with a recording if there is one. A key without a sentence in the main language of the pack is an error (`A460`), in another language a hint; the main language is used then.
- `one_of` picks from the seed of the person and does not take the same key twice in a row.
- `chance` is drawn once when the situation begins, and again each time the pause of `at most once per` is over while it lasts. It is not drawn in every tick, so 30 % means 30 %.
- A person says one sentence at a time. If two situations are true, the upper one goes first; the lower one is dropped if it is no longer true afterwards.
- How many people may talk at once is limited by OPTS, not by the script, nearest to the listener first.
- `say` may also stand in a sequence and then waits until the sentence is finished: `say welcome` in a conversation at the front door.
- The same seed gives the same sentences at the same times.

## 4.9 Connections

Parts that exchange air, current or heat have **ports**, and `connect` joins them.

```text
struct AirTank {
    volume: l
    inlet:  Port<Air>
    outlet: Port<Air>
}

struct Musterbus_18 {
    compressor: Compressor = new Compressor {}
    tank_1:     AirTank    = new AirTank { volume: 80 l }
    connect compressor.outlet -> tank_1.inlet
    connect tank_1.outlet -> door_2.supply through new Pipe { diameter: 8 mm, length: 4 m }
}
```

| Medium | Pushes | Flows |
| :--- | :--- | :--- |
| `Air` | pressure, `bar` | `l/min`, at normal pressure |
| `Current` | voltage, `V` | `A` |
| `Heat` | temperature, `degC` | `W` |

- Only ports of the same medium fit (`A470`). A port may have several connections.
- The arrow shows the intended direction. It does not stop anything from flowing back; a `CheckValve` or a `Diode` does.
- A port without a connection is closed. That gives a hint, because it is often forgotten.
- Scripts read `tank_1.inlet.pressure` and `.flow`, and never write them (`A190`). Influence comes from parts: open a valve, switch a compressor on.
- If a part is left out by `omit`, its connections go with it.
- A library of the engine calculates the network in fixed steps and always in the same order. What flows out on one side comes in on the other; nothing gets lost. Anima itself contains no equations for this.
- `variant`, `module` and `instance` may add connections, or cut one with `disconnect tank_1.outlet -> door_2.supply`.

## 4.10 Grammar of this part

The notation and the missing names are those of [part 1](01-types-and-objects.md).

```text
statement  += wait | all | first | atend | answered | emit | say
wait        = "wait" (expression | "until" expression ("within" expression)?)
all         = "all" block
first       = "first" block
atend       = "at" "end" block
answered    = "accept" expression? | "refuse" path record? | "hold"
emit        = "emit" name "(" arguments? ")"
say         = "say" (key | "one_of" "(" key ("," key)* ")")
key         = name ("(" arguments ")")?

operand    += ask
ask         = "ask" expression ("within" expression)? "{" items(answer "=>" (expression | statement | block)) "}"
answer      = "ok" ("(" name ")")? | "error" ("(" (path | name (":" path)?) ")")?
            | "some" "(" name ")" | "none"

trait      += question | event                      // in the braces
struct     += event | connect
field      += "state" name ":" type "=" expression "moves" "{" items(Case "=>" Case ("," Case)*) "}"
question    = "question" name "(" parameters? ")" ("->" type)? fails?
event       = "event" name "(" parameters? ")"
impl       += on
on          = "on" ( "ask" name "(" parameters? ")"
                   | "when" expression
                   | expression "." name ("(" name ("," name)* ")")?
                   | name pattern ) block

element    += rules | speech
rules       = "rules" TypeName ("(" parameters ")" "->" type | "of" path) "{" ((rule | "without" name) end)* "}"
rule        = "rule" name "priority" int ("replaces" name)? "when" ("always" | expression) block
speech      = "speech" TypeName "(" parameters ")" "{" (situation end)* "}"
situation   = "when" expression ("," limit)* block
limit       = "at" "most" "once" "per" expression | "chance" expression

connect     = ("connect" | "disconnect") way "->" way ("through" new)?
type       += "Port" "<" ("Air" | "Current" | "Heat") ">"
```

## 4.11 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | A short form for creating and starting an `Async` in one line? | `new Async(self.boot).execute()` as an expression that gives the `Async`; no extra word |
| O2 | Is a slideshow with times better as a table than as ten lines? | both: `for` over a list of image and time is ordinary Anima |
| O3 | Switching off after three faults in ten seconds: the right numbers? | measure in proof 1 |
| O4 | Which media do connections need besides air, current and heat? Coolant, fuel, data between control units | coolant next; data between control units are events and questions |
| O5 | Conversations between two people | a sequence with questions is enough; try it in proof 2 |
