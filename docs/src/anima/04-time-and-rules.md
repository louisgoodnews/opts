# Anima 4: Time and Rules

Part 4 of the [language specification](README.md). Draft, edition `2027`. It builds on [part 1](01-types-and-objects.md). So far only waiting is written; results in full, handshakes, state machines, `rules`, `speech` and connections follow ([ISS-258](../../planning/issues/tasks/ISS-258-anima-specification-part-4-time-and-rules.md)).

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

## 4.3 Grammar so far

```text
statement  += wait | all | first | atend
wait        = "wait" (expression | "until" expression ("within" expression)?)
all         = "all" block
first       = "first" block
atend       = "at" "end" block
ask         = "ask" expression ("within" expression)? "{" items(answer "=>" (expression | statement | block)) "}"
answer      = "ok" ("(" name ")")? | "error" ("(" (name | path) ")")?
operand    += ask
```

## 4.4 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | A short form for creating and starting in one line? | `new Async(self.boot).execute()` as an expression that gives the `Async`; no extra word |
| O2 | May the player interrupt a running sequence from outside, for example by pressing a key during the start? | the thing decides itself: its key function calls `cancel` |
| O3 | Is a slideshow with times better as a table than as ten lines? | both: `for` over a list of image and time is ordinary Anima |
