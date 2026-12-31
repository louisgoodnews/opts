# Anima 1: Types and Objects

Part 1 of the [language specification](README.md). Draft, edition `2027`.

---

## 1.1 Files and names

- A source file ends in `.anima`, is UTF-8 and has Unix or Windows line ends.
- A file is a **module**. Its name is its path in the pack: `transit/doors.anima` is `transit.doors`.
- `use transit.doors.SwingDoor` makes one name available. There is no form that imports everything.
- Everything in a module is visible to the pack. `public` makes it visible to other packs.
- Comments start with `//` and end with the line. `///` documents the element below it and is shown by the editor.
- A statement ends with the line. A line goes on inside open brackets and before a `|>`. There are no semicolons.

| Kind of name | Form | Example |
| :--- | :--- | :--- |
| Types, traits, variants, cases of an `enum` | words with capitals; `_` is allowed before a number | `SwingDoor`, `Musterbus_18` |
| Fields, functions, variables, modules, options | lower case with `_` | `open_time` |
| Instances | text in quotes | `"1520"` |

Names consist of ASCII letters, digits and `_`, and start with a letter. Another form is an error (`A101`), not a warning, so all packs look alike.

**Reserved words:** `accept` `all` `and` `ask` `at` `build` `connect` `else` `enum` `error` `fail` `false` `first` `fleet` `fn` `for` `from` `give` `hide` `if` `impl` `in` `install` `instance` `let` `module` `mut` `new` `not` `of` `ok` `omit` `on` `option` `or` `out` `public` `refuse` `return` `rule` `rules` `self` `sequence` `speech` `state` `struct` `switch` `test` `to` `trait` `true` `try` `use` `uses` `variant` `wait` `while` `within`

## 1.2 Values and types

| Type | Values | Written |
| :--- | :--- | :--- |
| `bool` | true or false | `true` |
| `int` | whole numbers, 64 bit | `42`, `1_000` |
| `number` | decimal numbers without a unit, 64 bit floating point | `0.75`, `30 %` (is `0.3`) |
| a unit, such as `kg` | a measured value | `17000 kg` |
| `money(EUR)` | an exact amount in the smallest coin | `2.90 EUR` |
| `text` | Unicode text; `{}` inserts a value | `"door {name} is open"` |
| `list<T>` | any number of values of one type | `[1, 2, 3]` |
| `optional<T>` | a value, or `none` | `none` |
| an `enum` | one of the named cases | `DoorState.Closed` |
| a `struct` | a thing with fields | `new SwingDoor {}` |
| a `trait` | any thing with this ability | |

- Whole numbers that leave their range, and a division by zero, are runtime faults. They stop the call and are reported; they never wrap around silently.
- A `number` is never infinite or "not a number". A calculation that would give one is a runtime fault as well.
- `==` compares `bool`, `int`, `text`, `money`, `enum` and `optional` of these. For `number` and measured values it is an error (`A110`), because rounding makes the answer worthless. Use `<`, `>` or `near(a, other: b, margin: 0.01 m)`.

**Ranges.** A type can be limited: `position: 0..1`, `speed_limit: 5 km/h..100 km/h`. Both ends belong to the range. A range without a unit is a `number`; `int(0..9)` limits whole numbers. A constant outside is an error (`A111`). A calculated value outside is held at the nearest end, and the editor reports it once per run.

**No implicit conversion.** `int` and `number` do not mix (`A112`): `number(count) * 0.5`. The one exception is a whole number written directly in the source, which may stand for a `number`: `2 * width`.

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
| Force, torque | `N` `kN`, `Nm` |
| Pressure | `Pa` `kPa` `bar` |
| Power, energy | `W` `kW` `MW`, `J` `kJ` `kWh` |
| Electricity | `V` `A` `Ah` |
| Temperature | `degC` `K` |
| Volume, flow | `l` `m3`, `l/min` |
| Frequency, sound | `Hz` `kHz`, `dB` |

- A unit follows its number after one space: `32 kW`. A compound unit is written without spaces: `10 m/s`. In `10 m / s`, `s` is a variable.
- Unit words are special only behind a number and in the place of a type. A variable may be called `m`.
- `*` and `/` combine quantities: `120 m / 10 s` is a speed. A result without a name in the table, such as `kg*m`, may be used inside a function, but not as the type of a field (`A122`).
- `+`, `-` and comparisons need the same quantity (`A120`).
- **Temperature:** `degC` is a point on the scale, `K` a point or a difference. `20 degC + 5 K` is `25 degC`; `20 degC + 5 degC` is an error (`A123`); `25 degC - 20 degC` is `5 K`.
- **`dB`** adds to `dB` only. `gain(-6 dB)` gives the factor.
- `number(length, unit: m)` gives the plain number in the named unit.

## 1.4 Written and inferred types

Types **must** be written for fields, options, `state`, `out`, parameters and return values (`A130`). A local variable takes the type of its first value:

```text
fn braking_distance(speed: m/s, deceleration: m/s2) -> m {
    let squared = speed * speed          // inferred
    return squared / (2 * deceleration)
}
```

- The compiler looks at the first value only, never at later uses. When that is not enough, as in `let found = []`, the type must be written (`A131`): `let found: list<Door> = []`.
- `types: explicit` in the pack file requires types for local variables too (`A132`).
- `let` never changes. `let mut` may change its value, but not its type (`A133`).

## 1.5 Functions

```text
fn nearest(doors: list<Door>, place: Point) -> optional<Door> { ... }
```

- The return type stands behind `->`. Without it, the function returns nothing.
- Every call names its arguments, except the first: `nearest(doors, place: stop)`. Leaving out a name is an error (`A140`). A wrong order can therefore not go unnoticed.
- A parameter may have a constant as its default: `chime: bool = true`.
- Two functions of one name in the same place are an error (`A141`). There is no overloading.
- A function may call itself only if it lists its errors (see part 4), and never in the `tick` phase (`A142`).
- `a |> f(b)` means `f(a, b)`: the left value becomes the first argument.
- A function that takes several ticks is a `sequence` (part 4).

**Operators**, from strong to weak. Operators of the same line are read from left to right.

| | |
| :--- | :--- |
| 1 | `.` call `()` element `[]` |
| 2 | `-x` |
| 3 | `*` `/` |
| 4 | `+` `-` |
| 5 | `..` |
| 6 | `<` `<=` `>` `>=` `==` `!=` `is` `in` |
| 7 | `not` |
| 8 | `and` |
| 9 | `or` |
| 10 | `\|>` |
| 11 | `else` |

Comparisons cannot be chained (`A143`): write `a < b and b < c`, or `b in a..c`.

## 1.6 Control flow

```text
let label: text = if doors.count > 2 { "long" } else { "short" }

switch door.phase {
    Closed         => lamp.off()
    Moving(speed)  => lamp.blink(rate: 2 Hz)
    Blocked        => lamp.on()
}

for door in doors { door.close() }
for i in 1..3     { gong.play() }
while tank.pressure < 8 bar { compressor.step() }
```

- A condition must be a `bool` (`A150`). `if count` does not exist; write `count > 0`.
- As a value, `if` needs an `else`, and both sides the same type (`A151`).
- `switch` must cover every case (`A152`). `else` covers the rest. For an `enum` of the own pack, `else` gives a hint, because it hides cases that are added later.
- `for i in 1..3` counts 1, 2, 3. The list of a `for` must not change inside its loop (`A153`).
- `break` and `continue` do not exist. A search ends with `return` from a function.

## 1.7 `enum`

```text
enum DoorPhase {
    Closed
    Moving(speed: number)
    Open
    Blocked(by: text)
}
```

Cases may carry values, which `switch` takes out. A branch that does not need them leaves them out, as `Blocked` does in section 1.6. `optional<T>` is such an `enum` with the cases `some(value)` and `none`.

## 1.8 `struct`

A `struct` says what a thing is and what it consists of.

```text
/// A two-leaf swing door.
struct SwingDoor {
    open_time:  s = 2.1 s            // definition, with a usual value
    width:      m                    // definition, must be given when created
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
- A field without a usual value must be given by `new` (`A162`). An unknown field is an error with the nearest known name as a suggestion (`A163`).
- A struct must not contain itself, not even through other structs (`A164`). Use an `optional` part.
- There is no inheritance.

## 1.9 `trait`

A `trait` says what a thing can do, without saying how.

```text
trait Door {
    out position: 0..1
    sequence open()
    sequence close()

    fn is_open() -> bool { return self.position > 0.95 }   // usual behaviour
}
```

- `out` is a value that everybody may read.
- A function with a body is the usual behaviour. An `impl` may replace it.
- A trait may demand others: `trait PowerDoor: Door + Electric`. This is a demand, not inheritance: nothing is passed on.
- `x is Door` asks for an ability. In the branch where it is true, `x` can be used as a `Door`. Asking for a struct is an error (`A170`).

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

- An `impl` **for a trait** must supply every `out` and every function that has no usual behaviour (`A180`), and nothing else (`A181`).
- `impl` only reads. `impl mut` may change the thing's own state (`A182`).
- One trait has at most one `impl` per struct (`A183`). An `impl` must stand in the pack of the struct or of the trait (`A184`), so two foreign packs cannot contradict each other. An instance may still have its own (part 2).
- `self` must be written. Without it, a name is a local variable or a parameter.

**Getters and setters** exist without being written. `door.open_time` reads. `door.open_time = 1.8 s` is possible only when the struct has an `impl mut` and the instance was created with `new mut` (`A185`). They can be written to check a value. Inside a setter, the assignment to its own field writes directly and does not call the setter again:

```text
impl mut SwingDoor {
    set open_time(value: s) {
        if value < 0.5 s { fail TooFast }
        self.open_time = value
    }
}
```

## 1.11 Ownership

Three rules. The compiler checks them without any extra notation.

1. **Every thing has one owner:** the thing it is a part of, the function that created it, or the world.
2. **Only the owner's side changes state.** Code writes `self.` state and nothing else (`A190`). To make another thing do something, call its functions.
3. **`give` moves a thing to a new owner.** The old name is dead afterwards (`A191`).

```text
let ticket = printer.print(fare: 2.90 EUR)
give ticket to passenger
log(ticket.number)              // error A191: the ticket was given to passenger
```

- A parameter lends a thing: the function may read it and call its functions, but not keep it (`A192`). To keep it, the function must receive it by `give`; its parameter is then written `ticket: give Ticket`.
- Values (`bool`, `int`, `number`, measured values, `money`, `text`, and `enum`, `list` and `optional` of these) are copied and can be used freely.
- To remember a thing without owning it, store a **reference**: `target: ref<Stop>`. The thing may disappear, so reading a reference gives an `optional`.

## 1.12 Grammar of this part

`x?` is optional, `x*` any number, `x+` at least one. `sep` is a comma or a new line.

```text
file        = use* element*
use         = "use" path
element     = "public"? (struct | trait | impl | enum | fn | sequence)
struct      = "struct" TypeName "{" (field sep)* "}"
field       = "state"? name ":" type ("=" expression)?
trait       = "trait" TypeName (":" path ("+" path)*)? "{" (out | signature body?)* "}"
out         = "out" name ":" type
impl        = "impl" "mut"? (path "for")? path "{" (outvalue | set | fn | sequence)* "}"
outvalue    = "out" name "=" expression
set         = "set" name "(" parameter ")" block
enum        = "enum" TypeName "{" (Case ("(" parameters ")")? sep)* "}"
signature   = ("fn" | "sequence") name "(" parameters? ")" ("->" type)?
fn          = signature block
parameters  = parameter ("," parameter)*
parameter   = name ":" "give"? type ("=" constant)?
type        = "bool" | "int" ("(" range ")")? | "number" | "text" | unit | range | path
            | "money" "(" currency ")" | ("list" | "optional" | "ref") "<" type ">"
range       = constant ".." constant
block       = "{" statement* "}"
statement   = let | assign | return | give | fail | for | while | expression
let         = "let" "mut"? name (":" type)? "=" expression
assign      = (name | "self" ("." name)+ | expression "." name) "=" expression
return      = "return" expression?
give        = "give" name "to" expression
fail        = "fail" TypeName record?
for         = "for" name "in" expression block
while       = "while" expression block
new         = "new" "mut"? path record
record      = "{" (name ":" expression sep)* "}"
```

An `expression` is built from the operators in section 1.5, with `if`, `switch`, `new` and calls as its smallest parts. `ask`, `try`, `else` for results, `wait`, `all` and `first` follow in part 4; instances and places in part 2.

## 1.13 Conformance tests

One test is one `.anima` file. The expected errors stand as comments in the line they belong to, and the first line names the rule:

```text
// rule 1.3 units: a length is not a time
struct Timer {
    pause: s = 2.1 m      // error A120
}
```

A compiler passes when it reports exactly the named errors in exactly these lines, and none elsewhere. Tests that must run use `test` blocks (part 3). Both compilers use the same files ([ISS-253](../../planning/issues/tasks/ISS-253-research-one-definition-of-the-language.md)).

## 1.14 Open

| # | Question | Tendency |
| :--- | :--- | :--- |
| O1 | A calculated value outside its range: hold it at the end, or a fault? | hold and report; a fault would stop a whole bus because of rounding |
| O2 | `text` for displays: is a limit of characters part of the type? | no, part of the display |
| O3 | Naming every argument but the first: too strict for `clamp(x, 0, 1)`? | `std` maths may be marked as an exception |
| O4 | The unit list: what do weather and heating still need? | decide with the first real uses, not in advance |
| O5 | Generic structs written by authors, such as `Buffer<T>` | not in the first edition; `list`, `optional` and `ref` only |
| O6 | The ADR writes `green(for: self)`, but `for` is reserved and cannot be read inside the function | a second, inner name: `green(for vehicle: Vehicle)` |
