# Lox

A tree-walk interpreter for the Lox programming language, implemented in Rust, based on Robert Nystrom's crafting interpreters book.

## Features

- Variables, expressions, conditionals, loops, and blocks
- Functions, recursion, and closures
- Classes, instances, methods, inheritance, `this`, and `super`
- Lists with a `length` property and `push`/`pop` methods
- A `clock()` native function
- `AssertTrue`, `AssertFalse`, and `AssertEquals` assertion statements
- Interactive prompt and script-file execution

## Requirements

- [Rust](https://www.rust-lang.org/tools/install), including Cargo

The project has no third-party Cargo dependencies.

## Run the interpreter

Run these commands from the repository root.

### Interactive prompt

```sh
cargo run
```

Enter Lox statements at the prompt. Enter a blank line to exit.

### Run a Lox script

On Windows (PowerShell):

```powershell
cargo run -- .\tests\test_class.lox
```

On macOS or Linux:

```sh
cargo run -- tests/test_class.lox
```

Replace `tests/test_class.lox` with the path to your `.lox` script. The scripts in `tests/` can also be run individually this way.

### Build an executable

```sh
cargo build --release
```

The release executable is written to `target/release/lox` (on Windows, `target/release/lox.exe`). You can run it with a script path, or without arguments to start the prompt:

On Windows (PowerShell):

```powershell
.\target\release\lox.exe .\path\to\script.lox
```

On macOS or Linux:

```sh
target/release/lox path/to/script.lox
```

## Lox example

```lox
fun greet(name) {
  print "Hello, " + name + "!";
}

class Counter {
  init(start) {
    this.value = start;
  }

  increment() {
    this.value = this.value + 1;
    return this.value;
  }
}

var counter = Counter(0);
greet("Lox");
print counter.increment();
```

Save the example in a file such as `hello.lox`, then run:

On Windows (PowerShell):

```powershell
cargo run -- .\hello.lox
```

On macOS or Linux:

```sh
cargo run -- hello.lox
```
