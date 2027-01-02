# Anima 1: Types and Objects

Part 1 of the [language specification](README.md). Draft, edition `2027`.

---

## 1.1 Files and names

- A source file ends in `.anima`, is UTF-8 and has Unix or Windows line ends.
- A file is a **module**. Its name is its path in the pack: `transit/doors.anima` is `transit.doors`.
- `use transit.doors.SwingDoor` makes one name available. There is no form that imports everything.
- Everything in a module is visible to the pack. `public` makes it visible to other packs.
- Comments start with `//` and end with the line. `///` documents the element below it and is shown by the editor.
- A statement ends with the line. A line goes on inside open `(` and `[`, and when the next line starts with a `.`. An `else` may follow `}` on the same or the next line. There are no semicolons.

| Kind of name | Form | Example |
| :--- | :--- | :--- |
| Types, traits, variants, cases of an `enum` | words with capitals; `_` is allowed before a number | `SwingDoor`, `Musterbus_18` |
| Fields, functions, variables, modules, options | lower case with `_` | `open_time` |
| Instances | text in quotes | `"1520"` |

Names consist of ASCII letters, digits and `_`, and start with a letter. Another form is an error (`A101`), not a warning, so all packs look alike.

**Reserved words:** `and` `ask` `else` `enum` `error` `fail` `fails` `false` `fn` `for` `from` `give` `if` `impl` `in` `instance` `is` `let` `module` `mut` `new` `none` `not` `of` `or` `public` `return` `self` `sequence` `struct` `switch` `to` `trait` `true` `try` `use` `variant` `wait` `while` `within`

They cannot name anything (`A102`), with one exception: they may be the outer name of a parameter, as in `green(for vehicle: Vehicle)` (section 1.5). All other words of the language, such as `state`, `out`, `set`, `first`, `at` or `test`, are special only where their construct begins, and are free as names elsewhere.

## 1.2 Values and types

| Type | Values | Written |
| :--- | :--- | :--- |
| `bool` | true or false | `true` |
| `int` | whole numbers, 64 bit | `42`, `1_000` |
| `float` | decimal numbers without a unit, 64 bit | `0.75`, `30 %` (is `0.3`) |
| a unit, such as `kg` | a measured value | `17000 kg` |
| `Money(EUR)` | an exact amount, counted in the smallest coin | `2.90 EUR` |
| `text` | Unicode text; `{}` inserts a value | `"door {name} is open"` |
| `Bool`, `Int`, `Float`, `Text` | like the small ones, or `none` | `none`, `0.75` |
| `Number` | an `int`, a `float` or `none` | `none`, `3`, `0.75` |
| `List<T>` | any number of values of one type | `[1, 2, 3]` |
| `Optional<T>` | a value, or `none` | `none` |
| an `enum` | one of the named cases | `DoorState.Closed` |
| a `struct` | a thing or a plain value with fields (section 1.11) | `new Leaf {}` |
| a `trait` | any thing with this ability | |

**Primitive or wrapped.** The primitive types `bool`, `int`, `float`, `text` and all units always have a value. They are never `none`, so nobody has to check. The types with a capital may be empty and serve as placeholders:

- `Float` is the short name of `Optional<float>`; the same holds for `Bool`, `Int` and `Text`. For units and things the long form is used, `Optional<bar>` and `Optional<Door>`, because `mW` and `MW` already mean two different things and a `Door` must not be empty without notice.
- A `float` can be stored in a `Float`. The other way needs a decision for the empty case (`A115`): `reading else 0.0`.
- `Number` keeps its kind while running: `n.is_int()`, `n.is_float()`, `n.to_float() else 0.0`. It cannot be used in calculations directly (`A116`). It costs a check at each use, so `float` is better for whatever is calculated in every tick.

- Whole numbers that leave the 64-bit range of `int`, and a division by zero, are runtime faults. They stop the call and are reported; they never wrap around silently. A declared range is not this case: it is held (see **Ranges**).
- A `float` is never infinite or "not a number". A calculation that would give one is a runtime fault as well.
- **Decimal numbers give the same result on every machine:** IEEE 754 binary64, rounded to the nearest even value, never fused or reordered by the compiler. `std` has its own `sin`, `sqrt` and so on, and does not use those of the system.
- **Money** allows `+`, `-`, comparison, and `*` with an `int`, all within one currency. Every other money operation, such as `*` with a `float`, and every mixing of currencies is an error (`A113`). Everything else must say how it rounds: `round_money(price, times: 0.8, to: 0.05 EUR)`. An amount finer than the smallest coin is an error (`A114`).
- In text, `\n`, `\"`, `\\` and `\{` are the escapes. `{speed:1}` writes one decimal place; without it, the shortest form that reads back as the same number is used. A limit of characters is not part of `text`: a display sets its own limit. **Decided 2026-12-31** (section 1.15, O2).
- **Generic types.** Edition 2027 has no generic structs or traits written by authors. The generic types are those of the language: `List<T>`, `Optional<T>`, `Ref<T>`, `Async<T>`, and `Port<medium>` for connections ([part 4, section 4.9](04-time-and-rules.md)). **Decided 2026-12-31** (section 1.15, O5).

**Comparing.** Comparisons are methods, and their answer is a `bool`. They cannot fail, because the compiler has checked the types before.

| Method | True when |
| :--- | :--- |
| `a.equals(b)`, `a.equals_any(b, c)` | the values are equal; equal to at least one |
| `a.near(b, margin: 0.01 m)` | the distance is at most the margin |
| `a.greater(b)`, `a.less(b)`, `a.at_least(b)`, `a.at_most(b)` | as the name says; `>`, `<`, `>=` and `<=` are the short forms |
| `a.greater_all(b, c)`, `a.greater_any(b, c)` | greater than all of them; than at least one. The same for `less`, `at_least` and `at_most` |
| `a.between(b, and: c)` | within both ends, ends included; `a in b..c` is the short form |
| `a.is_none()`, `a.has_value()` | the placeholder is empty; is filled |

- `equals_any`, `greater_all` and their relatives take any number of values without names. Together with the maths of `std` (section 1.5), they are the only exceptions to the rule on names.
- There is no `==` and no `!=` (`A117`). Write `equals` and `not a.equals(b)`.
- `equals` does not exist for `float`, measured values, and anything that contains them (`A110`), because rounding makes the answer worthless. Use `near`.
- A placeholder must be filled before it can be compared by size (`A115`): `(reading else 0.0) > 5`.

**Ranges.** A type can be limited: `position: 0..1`, `speed_limit: 5 km/h..100 km/h`. Both ends belong to the range. A range without a unit is a `float`; `int(0..9)` limits whole numbers. A constant outside is an error (`A111`). A calculated value outside is held at the nearest end, and the editor reports it once per run. An expression always has the type without the range; the range is applied when a value is stored or passed.

**No implicit conversion.** `int` and `float` do not mix (`A112`): `float(count) * 0.5`. A whole number written directly in the source may stand for a `float`: `2 * width`.

These steps happen by themselves, because nothing can go wrong in them: units of one quantity, `float` to `Float`, `int` or `float` to `Number`, `T` to `Optional<T>`, a struct to a trait that it has, and `mut T` to `T`.

## 1.3 Units

A unit in the place of a type means "a value of this quantity". Any unit of the same quantity fits and is converted:

```text
open_time: s = 2100 ms      // fine, stored as 2.1 s
open_time: s = 2.1 m        // error A120: a length is not a time
open_time: s = 2.1          // error A121: a unit is missing
```

| Quantity | Units |
| :--- | :--- |
| Length | `mm` `cm` `m` `km` |
| Time | `ms` `s` `min` `h` |
| Mass | `g` `kg` `t` |
| Speed | `m/s` `km/h` |
| Acceleration | `m/s2` |
| Angle | `deg` `rad` |
| Rotation | `rpm` `rad/s` |
| Force | `N` `kN` |
| Torque | `Nm` |
| Pressure | `Pa` `kPa` `bar` |
| Power | `W` `kW` `MW` |
| Energy | `J` `kJ` `kWh` |
| Voltage | `V` |
| Current | `A` |
| Charge | `As` `Ah` |
| Temperature | `degC` `K` |
| Volume | `l` `m3` |
| Flow | `l/min` `m3/s` |
| Frequency | `Hz` `kHz` |
| Sound level | `dB` |

Each row is one quantity. Units of different rows never convert into each other, which keeps `Nm` apart from `N` and `J`, and `dB` apart from `Hz`.

- A unit follows its number after one space: `32 kW`. A compound unit is written without spaces: `10 m/s`. In `10 m / s`, `s` is a variable.
- Unit words are special only behind a number and in the place of a type. A variable may be called `m`.
- Where a value is expected, a sign directly before a number belongs to it (`count-1` is still a subtraction): `-5 degC` is five degrees below zero.
- `*` and `/` combine quantities: `120 m / 10 s` is a speed. A result without a name in the table, such as `kg*m`, may be used inside a function, but not as the type of a field (`A122`).
- `+`, `-` and comparisons need the same quantity (`A120`).
- **Temperature:** `degC` is a point on the scale, `K` a difference. They never convert into each other (`A123`). `20 degC + 5 K` is `25 degC`, `25 degC - 20 degC` is `5 K`, and `20 degC + 5 degC` is an error. `average(temperatures)` exists for points.
- **Angle is a quantity of its own.** This keeps `Nm` apart from `J`, and `Hz` apart from `rad/s`: torque times rotation is a power, `1 / 2 s` is a frequency. Where an angle disappears, a function says so: `rolling_speed(rotation, radius: 0.48 m)`, `torque(force, lever: 0.3 m)`.
- **`dB`** adds to `dB` only. `gain(-6 dB)` gives the factor for the amplitude, about `0.501`.
- **Stored** is always the first unit of this list: m, s, kg, m/s, m/s2, rad, rad/s, N, Nm, Pa, W, J, V, A, As, degC, K, m3, m3/s, Hz, dB.
- `float(length, unit: m)` gives the plain number in the named unit.

## 1.4 Written and inferred types

Types **must** be written for fields, options, `state`, `out`, parameters and return values (`A130`). A local variable takes the type of its first value:

```text
fn braking_distance(speed: m/s, deceleration: m/s2) -> m {
    let squared = speed * speed          // inferred
    return squared / (2 * deceleration)
}
```

- The compiler looks at the first value only, never at later uses. When that is not enough, as in `let found = []`, the type must be written (`A131`): `let found: List<Door> = []`.
- `types: explicit` in the pack file requires types for local variables too (`A132`).
- A `let` never changes. A variable that changes says so in its type, and the type must then be written: `let speed: mut float = 0.0`. It may get another value, but not another type (`A133`).
- **Reserving a variable** works in two ways: with a placeholder, `let reading: mut Float = none`, or without a value, `let pressure: bar`. In the second case the compiler checks that every path sets it exactly once before it is read (`A134`).

## 1.5 Functions

```text
fn nearest(doors: List<Door>, place: Point) -> Optional<Ref<Door>> { ... }
```

- The return type stands behind `->`. Without it, the function returns nothing.
- Every call names its arguments: `nearest(doors, place: stop)`. Only the first may go without a name; leaving out another one is an error (`A140`). A wrong order can therefore not go unnoticed. **Decided 2026-12-31** (section 1.15, O3): the maths of `std`, such as `clamp(x, 0, 1)`, is the exception. `std` marks these functions in its own declarations, and their arguments may all go without names. Author code gets no such mark, so `A140` applies to every other function.
- A parameter can have an outer name for the caller and an inner one for the body: `fn green(for vehicle: Vehicle)` is called `green(for: bus)`.
- **`mut fn`** marks a function that changes the state of its thing. Every `sequence` counts as `mut`. A plain `fn` must not call one, neither on `self` nor on a parameter; it must not use a setter, start an `Async` or `emit` (`A144`). Whoever reads `fn` knows that nothing happens. The same holds for `out` and for the conditions of rules.
- **`fails`** lists the errors a function can report: `fn read() -> bar fails SensorBroken`. It must be written in traits and for `public` functions (`A145`). Elsewhere the compiler works it out.
- A parameter may have a constant as its default: `chime: bool = true`.
- Two functions of one name in the same place are an error (`A141`). There is no overloading.
- In the `tick` phase, functions must not call themselves, directly or through others (`A142`). Where the compiler cannot see it, because a trait stands in between, the instruction budget ends the call.
- **A function without brackets is handed over, not called.** This is possible only as an argument of `pipe`, `pipe_each`, `new Async` and `world.provoke` (`A147`); functions cannot be stored in this edition.
- **`pipe`** hands a value to a function as its first argument. It exists on everything, and the result can be piped again:

```text
let next = bus.doors.pipe(working).pipe(nearest, place: stop)     // both take the whole list
let names = passengers.pipe_each(name_of)                         // takes one passenger
```

`x.pipe(f, place: b)` means `f(x, place: b)`. `pipe` hands over the whole value, also when it is a list; `pipe_each` calls the function for each element and gives a list. If a step can fail, the chain ends there, and the error is dealt with once, at its end.

- A function that takes several ticks is a `sequence` (part 4).

**Operators**, from strong to weak. Operators of the same line are read from left to right.

| | |
| :--- | :--- |
| 1 | `.` call `()` element `[]` |
| 2 | `-x` |
| 3 | `*` `/` |
| 4 | `+` `-` |
| 5 | `..` |
| 6 | `<` `<=` `>` `>=` `is` `in` |
| 7 | `not` |
| 8 | `and` |
| 9 | `or` |
| 10 | `else` |

`else` as an operator gives a replacement for an error or for `none`. It ends a `let`, an assignment, a `return` or an argument; anywhere else it needs parentheses (`A146`): `if (tank.read() else 0 bar) < 5 bar { ... }`.

Comparisons cannot be chained (`A143`): write `a < b and b < c`, or `b in a..c`.

## 1.6 Control flow

```text
let label: text = if doors.count > 2 { "long" } else { "short" }

switch door.phase {
    Closed         => lamp.off()
    Moving(speed)  => lamp.blink(rate: 2 Hz)
    Open           => lamp.on()
    Blocked        => lamp.blink(rate: 5 Hz)
}

for door in doors { try door.close() }
for i in 1..3     { gong.play() }
while tank.pressure < 8 bar { compressor.step() }
```

- A condition must be a `bool` (`A150`). `if count` does not exist; write `count > 0`.
- A block that is used as a value has the value of its last line.
- In the head of `if`, `switch`, `for` and `while`, a `new ... { }` needs parentheses, because `{` begins the block there.
- As a value, `if` needs an `else`, and both sides the same type (`A151`).
- `else` directly before `=>` always begins a case, never the other half of an `if`.
- `switch` must cover every case (`A152`). `else` covers the rest. For an `enum` of the own pack, `else` gives a hint, because it hides cases that are added later.
- `for i in 1..3` counts 1, 2, 3. A range with two `int` ends consists of `int` here. A range that runs backwards has no elements.
- Positions in a list begin at 1. `speeds[i]` gives an `Optional`: a position outside `1` to the length of the list gives `none`. For a list of things, `self.doors[i]` lends the door: it can be used in `if self.doors[2] is some(door) { ... }`, but not kept, because the list goes on owning it.
- `for` runs over the list as it was at the start. Changes inside the loop do not disturb it.
- `break` and `continue` do not exist. A search ends with `return` from a function.

## 1.7 `enum`

```text
enum DoorPhase {
    Closed
    Moving(speed: float)
    Open
    Blocked(by: text)
}
```

The full name of a case is `DoorPhase.Closed`. Where the type is known, `Closed` is enough. Values in a pattern stand in the order of the declaration. Cases may carry values, which `switch` takes out. A branch that does not need them leaves them out, as `Blocked` does in section 1.6. `Optional<T>` is such an `enum` with the cases `some(value)` and `none`; these two are written small because they belong to the language.

An **error** is declared in the same way as a struct: `error DoorBlocked { by: text }`. Only errors can stand behind `fail` and `fails` (`A154`).

## 1.8 `struct`

A `struct` says what a thing is and what it consists of.

```text
/// A two-leaf swing door.
struct SwingDoor {
    open_time:  s = 2.1 s            // definition, with a usual value
    width:      m = 1.2 m            // definition
    state phase: DoorPhase = Closed  // state
    left_leaf:  Leaf = new Leaf {}   // part
    right_leaf: Leaf = new Leaf {}
}
```

| Kind | Written | Changed by |
| :--- | :--- | :--- |
| Definition | `name: Type` | nobody, or the setters of a `mut` instance |
| State | `state name: Type = value` | the thing's own `impl mut` |
| Part | a field whose type is a struct or a trait | as a definition; its own state is its own affair |

- A struct has **getters only**. It contains no functions (`A160`).
- State must have a start value (`A161`).
- A field without a usual value must be given by `new` (`A162`). A usual value may use constants and the fields above it. An unknown field is an error with the nearest known name as a suggestion (`A163`).
- A struct must not contain itself, not even through other structs (`A164`). Use an `Optional` part.
- There is no inheritance.

## 1.9 `trait`

A `trait` says what a thing can do, without saying how.

```text
trait Door {
    out position: 0..1
    sequence open() fails DoorBlocked
    sequence close() fails DoorBlocked

    fn is_open() -> bool { return self.position > 0.95 }   // usual behaviour
}
```

- `out` is a value that everybody may read.
- A function with a body is the usual behaviour. An `impl` may replace it.
- A trait may demand others: `trait PowerDoor: Door + Electric`. This is a demand, not inheritance: nothing is passed on.
- `x is Door` asks for an ability. In the `if` branch, and behind an `and`, `x` can then be used as a `Door`. This works for `let` names and parameters only, because a field could change in between. Asking for a struct is an error (`A170`).

## 1.10 `impl`

An `impl` gives a struct its general behaviour.

```text
impl mut Door for SwingDoor {
    out position = (self.left_leaf.position + self.right_leaf.position) / 2

    sequence open() {
        all {
            self.left_leaf.move_to(1)
            self.right_leaf.move_to(1)
        }
    }
    sequence close() {
        all {
            self.left_leaf.move_to(0)
            self.right_leaf.move_to(0)
        }
    }
}

impl SwingDoor {                                  // without a trait
    fn total_width() -> m { return self.width }
}
```

- An `impl` **for a trait** must supply every `out` and every function that has no usual behaviour (`A180`), and nothing else (`A181`). It must not report errors that the trait does not list (`A186`). A field or state of the same name does not supply an `out` by itself; write `out position = self.position`.
- `impl` only reads: it holds no `mut fn` and no `sequence` (`A182`). `impl mut` may change the thing's own state.
- An `out` expression only reads.
- One trait has at most one `impl` per struct (`A183`). An `impl` must stand in the pack of the struct or of the trait (`A184`), so two foreign packs cannot contradict each other. An instance may still have its own (part 2).
- If two traits of a struct have a function of the same name, the call names the trait: `Door.open(entrance)` (`A187`).
- `self` must be written. Without it, a name is a local variable or a parameter.

**Getters and setters** exist without being written.

- **Getters** exist for everything. A computed value is an `fn` or an `out`.
- **Setters** exist for definitions, never for state. They need an `impl mut` and a thing that was created with `new mut`.
- `mut SwingDoor` is the type of such a thing. A function that sets something must ask for it (`A185`):

```text
mut fn make_faster(door: mut SwingDoor) {
    try door.open_time = 1.8 s        // "try", because this setter can fail
}
```

A `mut T` can be used where a `T` is wanted, but not the other way round (`A188`). What is set is checked at once and takes effect at the next tick. If something is set twice in one tick, the later one counts.

`mut` may stand in front of the type of a variable, of a parameter, and inside `Optional`, `List`, `Ref` and `Async`; not in front of the type of a field (`A135`). On `Optional` and `List` it concerns the variable, inside the brackets the thing: `let door: mut Optional<Door>` may get another door, `Optional<mut Door>` holds one whose definition can be set.

A setter can be written to check a value. Inside it, the assignment to its own field writes directly. It is the only place where the thing's own code writes a definition (`A189`):

```text
impl mut SwingDoor {
    set open_time(value: s) fails TooFast {
        if value < 0.5 s { fail TooFast }
        self.open_time = value
    }
}
```

The uses of `mut` side by side:

| Written | Allows | Needs |
| :--- | :--- | :--- |
| `mut fn`, `sequence` in an `impl mut` | changing **state** | nothing: works on every instance, also on an unchangeable AI bus |
| `new mut`, `mut T` of a thing | changing the **definition** | the instance must have been created that way |
| `mut T` of a value | giving a **variable** another value | nothing |

There is no `immut`: leaving out `mut` is the only form, and it means that nothing can be changed from outside.

## 1.11 Ownership

There are **values** and **things**.

- **Values** are copied: the primitive types, `Number`, `Money`, and every `enum`, `List`, `Optional` and `struct` that consists only of values and has neither state nor an `impl mut`. A `Point` is a value.
- Everything else is a **thing**: a door, a ticket, a bus. It exists once.

Five rules for things. The compiler checks them without extra notation, apart from the word `give`.

1. **Every thing has one owner:** the thing it is a part of, the function that created it, or the world.
2. **Only a thing itself changes its state.** Code writes `self.name`, exactly one step (`A190`). `self.left_leaf.phase = Open` is an error; call `self.left_leaf.move_to(1)`.
3. **`give` moves a thing to a new owner.** The old name is dead afterwards (`A191`), also when it was given away in only one branch. Inside a loop, a thing from outside the loop cannot be given (`A193`). `let b = a` is not possible for a thing (`A194`); write `let b = give a`.
4. **A parameter only lends.** The function may use the thing, but not keep it, give it away or return it (`A192`), unless the parameter is declared with `give`.
5. **Nothing lent survives a wait.** A sequence and an `Async` therefore take only values, a `Ref`, or things by `give` (`A197`). A name from `is some(stop)` ends at the next `wait` (`A198`); ask again behind it.

```text
trait Receiver {
    mut fn receive(item: give Ticket)
}

let ticket = printer.print(fare: 2.90 EUR)    // the function that creates it hands it to us
self.tray.receive(give ticket)
log(ticket.number)                            // error A191: the ticket was given away
```

- `give ticket to tray` means the same as `tray.receive(give ticket)`. It needs a function `receive` with a matching parameter (`A195`), and `tray` must be an own part. A **foreign** thing, such as a passenger, is asked instead, because it may refuse: `ask passenger.take(item: give ticket)` (part 4, section 4.4).
- `return` passes a new thing to the caller. Something lent can be returned only as a reference.
- A part can be given away only if its field is `Optional`; the field is `none` afterwards (`A196`).
- **References** remember a thing without owning it: `target: Ref<Stop> = Ref(stop)`. The thing may disappear, so using a reference gives an `Optional`: `if self.target is some(stop) { ... }`. A reference is a value.

## 1.12 Grammar of this part

`x?` is optional, `x*` any number. `items(x)` is `(x (sep x)* sep?)?`, where `sep` is a comma or a new line. `end` is a new line, or the `}` that follows.

```text
file        = use* element*
use         = "use" path end
element     = "public"? (struct | error | trait | impl | enum | fn | sequence)
struct      = "struct" TypeName "{" items(field) "}"
error       = "error" TypeName ("{" items(field) "}")?
field       = "state"? name ":" type ("=" expression)? ("on" "fault" pattern)? moves?   // "on fault" and "moves": state only (part 4, 4.6)
            | "option" name ":" type "=" expression     // part 2, section 2.5
moves       = "moves" "{" items(Case "=>" Case ("," Case)*) "}"
trait       = "trait" TypeName (":" path ("+" path)*)? "{" ((out | signature block?) end)* "}"
out         = "out" name ":" type
impl        = "impl" "mut"? (path "for")? path "{" ((outvalue | set | fn | sequence) end)* "}"
outvalue    = "out" name "=" expression
set         = "set" name "(" parameter ")" fails? block
enum        = "enum" TypeName "{" items(Case ("(" parameters ")")?) "}"
signature   = ("mut"? "fn" | "sequence") name "(" parameters? ")" ("->" type)? fails?
fails       = "fails" path ("," path)*
fn          = signature block                  // "fn" and "sequence" alike
parameters  = parameter ("," parameter)*
parameter   = outer? name ":" "give"? type ("=" constant)?
outer       = name | reserved word

type        = "mut"? plain
plain       = "bool" | "int" ("(" range ")")? | "float" | "text" | unit | range
            | "Bool" | "Int" | "Float" | "Text" | "Number" | "Money" "(" currency ")"
            | ("List" | "Optional" | "Ref") "<" type ">" | "Async" ("<" type fails? ">")? | path
range       = constant ".." constant
path        = (name ".")* (TypeName | name)

block       = "{" (statement end)* "}"
statement   = let | assign | return | give | fail | for | while | expression
let         = "let" name (":" type)? ("=" expression)?
assign      = "try"? (name | expression "." name) "=" expression
return      = "return" expression?
give        = "give" (name | "self" "." name) "to" expression
fail        = "fail" path record?
for         = "for" name "in" expression block
while       = "while" expression block

expression  = the operators of section 1.5, over tried
tried       = "try"? operand                   // "try" covers the whole chain a.b().c()
operand     = literal | name | TypeName | "self" | "(" expression ")" | "[" items(expression) "]"
            | if | switch | new | "give" (name | "self" "." name)
            | operand "." (name | TypeName) | operand "(" arguments? ")" | operand "[" expression "]"
arguments   = argument ("," argument)*
argument    = (outer ":")? expression
if          = "if" expression block ("else" (if | block))?
switch      = "switch" expression "{" items(pattern "=>" (expression | statement | block)) "}"
pattern     = path ("(" name ("," name)* ")")? | constant | range | "else"
test        = expression "is" pattern          // one of the operators
new         = "new" "mut"? path record | "new" "Async" "(" arguments ")"
record      = "{" items(name ":" expression) "}"
literal     = "true" | "false" | "none" | number | measured value | money | text
constant    = "-"? literal | path
```

`ask`, `wait`, `all` and `first` follow in part 4; instances and places in part 2.

## 1.13 Reading errors

| Code | Meaning |
| :--- | :--- |
| `A001` | a character that Anima does not know, or an unknown escape in a text |
| `A002` | a text that is not closed on its line, or a `{` in it without `}` |
| `A003` | a number that is not written correctly or does not fit its type |
| `A004` | something specific was expected, such as `}` or a name |
| `A005` | a value was expected |
| `A006` | a new line was expected: two statements on one line |
| `A007` | nested deeper than 64 levels |
| `A008` | a word behind a number that is no unit |

After an error, reading goes on at the next line or element, so that one mistake does not hide the others and does not cause a row of further messages.

## 1.14 Conformance tests

One test is one `.anima` file. The expected errors stand as comments in the line they belong to, and the first line names the rule:

```text
// rule 1.3 units: a length is not a time
struct Timer {
    pause: s = 2.1 m      // error A120
}
```

A compiler passes when it reports exactly the named errors in exactly these lines, and none elsewhere. Tests that must run use `test` blocks (part 3). Both compilers use the same files ([OPTS-253](../../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md)).

## 1.15 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | A calculated value outside its range: hold it at the end, or a fault? | Decided 2026-12-31: held at the nearest end and reported once per run; only a 64-bit overflow is a fault (section 1.2) |
| O2 | `text` for displays: is a limit of characters part of the type? | Decided 2026-12-31: no, part of the display (section 1.2) |
| O3 | Naming every argument but the first: too strict for `clamp(x, 0, 1)`? | Decided 2026-12-31: the maths of `std` may be marked as an exception; all other functions keep `A140` (section 1.5) |
| O4 | The unit list: what do weather and heating still need? | Decided 2027-01-02: units for weather and heating come with their domain steps ([ADR-0061](../adr/0061-anima-language.md), order of work, step 5; [decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
| O5 | Generic structs written by authors, such as `Buffer<T>` | Decided 2026-12-31: not in edition 2027; the generic types are those of the language, `Port<medium>` included (section 1.2) |
| O6 | Lists begin at 1. This suits "door 1" and OMSI authors less than programmers expect | Decided 2027-01-02: lists begin at 1 (section 1.6), to be tested with authors; no milestone names this test yet ([decision 0097](../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)) |
