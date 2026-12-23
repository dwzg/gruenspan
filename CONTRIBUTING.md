# Contributing

- **`gruenspan` knows no part, `gruenspan-parts` knows no board.** Board sizes, net names and housings belong in the board's crate.
- **No number without its origin.** `.source("document, page")` for one you have looked up yourself, `.unchecked("what it is")` for any other.
  Only decisions of the design go without.
- **A reason for every rule.** `require()` takes one: a datasheet and its section, or what went wrong without it.
- **What nobody can tell is not met.** A missing model, voltage or limit shows up as *not checked*.
- **Changed behaviour needs a test**, and a check needs one with a mistake in it that it has to find.
- **`design.json` is Leiterbahn's format 1 and more.** gruenspan makes the board itself now, so it may ask for things Leiterbahn does not
  know, like the rule `past`. Leiterbahn refuses such a file; it does not pass over what it cannot check.

Before a commit:

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # needs ngspice
cargo run -p probe-wink           # must leave design.json and names.json as they are
cargo run -p can-node             # the same, and firmware/src/board.rs
(cd examples/can-node/chip && cargo clippy --release -- -D warnings)    # rustup gets the toolchain it needs
```
