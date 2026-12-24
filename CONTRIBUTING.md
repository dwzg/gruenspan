# Contributing

- **`gruenspan` knows no part, `gruenspan-parts` knows no board, `gruenspan-worlds` knows no device.** Board sizes, net names and housings belong in the board's crate.
- **No number without its origin.** `.source("document, page")` for one you have looked up yourself, `.unchecked("what it is")` for any other.
  Only decisions of the design go without.
- **A reason for every rule.** `require()` takes one: a datasheet and its section, or what went wrong without it.
- **What nobody can tell is not met.** A missing model, voltage or limit shows up as *not checked*.
- **A model says what it rests on.** One that knows no switching works without a coil too. `needs()` says what has to be around the part for the model to hold, with the page.
- **Changed behaviour needs a test**, and a check needs one with a mistake in it that it has to find.
- **No part without a reason.** On a board with scenes, a fault that nobody notices needs a scene in which it matters, or `because()` with
  the reason why not. "The model does not know it" is a reason, and has to say so.
- **A block with a record keeps its word.** If the test says that a version's number is too small, either the change is wrong or the number is. `GRUENSPAN_KEEP=1 cargo test -p gruenspan-parts
  --test models number` writes a new record: when a version goes out, and not to make a test pass.
- **`design.json` is Leiterbahn's format 1 and more.** gruenspan makes the board itself now, so it may ask for things Leiterbahn does not
  know, like the rule `past`. Leiterbahn refuses such a file; it does not pass over what it cannot check.

Before a commit:

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # needs ngspice
cargo run -p probe-wink           # must leave design.json and names.json as they are
cargo run -p can-node             # the same, and firmware/src/board.rs
cargo run --release -p can-node --example knows     # the same: writes what the firmware knows of its board. Four minutes
cargo run --release -p can-node --example papers    # after a change to the circuit, its scenes or a model: writes papers.md
(cd examples/can-node/chip && cargo clippy --release -- -D warnings)    # rustup gets the toolchain it needs
```
