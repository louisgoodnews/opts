# Principles

The short form of the philosophy in [standards.md](../src/contributing/standards.md). The section numbers
below are its sections; the text there decides.

1. **Specification first.** Write or update the document before the code
   ([CONTRIBUTING.md](../../CONTRIBUTING.md), "Documentation-Driven Development").
2. **Optimise for the reader.** Clarity over cleverness, honest names, units in names (1.1).
3. **Data over hierarchy.** Model the domain as structs and enums, and put behaviour in free functions (3.1).
   Methods are fine for natural operations on one type, trait implementations, builders and constructors.
4. **Illegal states cannot be written down.** Use the type system, not comments and assertions (1.2).
5. **Fail fast, loud and local** (1.3). The exception is user content: OPTS does not crash on a malformed OMSI
   file, it logs and continues.
6. **Little nesting.** Guard clauses, `let else` and small functions keep the main path flat (1.5). Beyond three
   levels a function is hard to read.
7. **Bounded size.** At most 150 lines of code per `.rs` file and 80 per function; aim for 40 (1.6, 3.7). *(script)*
8. **Abstraction comes late.** Extract at the fourth copy, not before (1.7).
9. **Parsing is pure.** No I/O in parsers; side effects sit at the edges (3.4).
10. **One purpose** per function, file and crate. If its description needs an "and", split it (1.6, 3.6).

The template project has stricter forms of some of these: at most two nested blocks, no `&mut self` methods,
extraction at the third copy, and size limits that count comments and blank lines. OPTS did not adopt them
([decision 0059](../decisions/0059-template-alignment-decisions.md) D3,
[decision 0093](../decisions/0093-template-structure-adopted.md)).
