# Contributing

- **`gruenspan` knows no part, `gruenspan-parts` knows no board.** Board sizes, net names and housings belong in the board's crate.
- **No number without its origin.** `.source("document, page")` for one you have looked up yourself, `.unchecked("what it is")` for any other.
  Only decisions of the design go without.
- **A reason for every rule.** `require()` takes one: a datasheet and its section, or what went wrong without it.
- **What nobody can tell is not met.** A missing model, voltage or limit shows up as *not checked*.
- **Changed behaviour needs a test**, and a check needs one with a mistake in it that it has to find.
- **`design.json` stays readable for Leiterbahn** (format 1) until gruenspan can make the board itself.

Before a commit:

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # needs ngspice
cargo run -p probe-wink           # must leave design.json and names.json as they are
```
