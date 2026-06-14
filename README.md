# Go Linter Written in Rust

## 1. About the Project

This project designs and implements a linter for the Go programming language. The linter is written in Rust and uses Tree-sitter as its parsing backend. Its primary purpose is to detect common programming mistakes and bad practices in Go source code, with a particular focus on rules derived from the book _100 Go Mistakes and How to Avoid Them_ by Teiva Harsanyi.

Unlike compiler-based analyzers that rely on language-specific ASTs and type-checking infrastructure, this project performs analysis on a concrete syntax tree (CST). This design choice allows the linter to remain decoupled from the Go compiler toolchain while still providing precise diagnostics and source-level feedback.

The project is structured as a standalone command-line tool that processes a Go source file and reports detected issues in a human-readable format. The implementation emphasizes modular rule design, extensibility, and clarity of analysis.

---

## 2. How It Works

The linter follows a multi-stage static analysis pipeline:

### 2.1 Input Processing

The tool accepts a Go source file as input via the command-line interface. The file is read as plain text and passed to the parsing stage.

### 2.2 Parsing

The Go source code is parsed using [Tree-sitter](https://github.com/tree-sitter/tree-sitter) through its Rust bindings. Tree-sitter produces a CST.

### 2.3 Syntax Tree Analysis

The generated CST serves as the primary data structure for analysis. The linter traverses the tree and applies a set of independent linting rules. Each rule inspects specific node patterns and, when necessary, derives limited contextual information such as variable scopes or control-flow hints.

### 2.4 Rule Execution

Linting rules are implemented as separate modules. Each rule operates on the CST and may:

- Match specific syntax patterns
- Track identifiers and scopes
- Analyze local control flow
- Emit diagnostics when a violation is detected

### 2.5 Diagnostics and Output

All diagnostics produced by the rules are collected and reported to the user. Each diagnostic includes:

- File name
- Source location (line and column)
- Rule identifier
- Descriptive message

### Pipeline Summary

```
Go source code → Tree-sitter parsing → Concrete syntax tree → Rule-based analysis → Diagnostics output
```

---

## 3. Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (includes `cargo`) — 1.80 or newer recommended

### Install from source

```bash
git clone <repository-url>
cd golint
cargo install --path .
```

This compiles a release build and places the `golint` binary in `~/.cargo/bin/`, which is added to `PATH` automatically by the Rust installer.

### Verify the installation

```bash
golint --version
```

### Updating after code changes

Re-run the same command from the project directory:

```bash
cargo install --path .
```

---

## 4. CLI

```
golint <FILE>
```

**Example:**

```
$ golint main.go
main.go:12:5 [variable_shadowing] Variable `err` shadows variable from outer scope
main.go:27:3 [ignored_error] Error value assigned to blank identifier
```

---

## 5. Linting Rules

### General Rules

`Unused Variables`
Detects variables that are declared but never referenced within their scope.

`Ignored Error Values`
Reports function calls that return an error value which is neither assigned nor checked.

`Variable Shadowing`
Detects redeclarations of variables in inner scopes that shadow variables from outer scopes.

`Defer Statements Inside Loops`
Warns when `defer` statements are used inside loops, which delays resource release until the surrounding function returns rather than the end of the loop iteration.

`Unused and Duplicate Imports`
Detects and reports duplicate or unused import declarations.

`Unreachable Code`
Detects statements that appear after control-flow terminating statements such as `return` or `panic`.

`Empty Code Blocks`
Reports empty blocks in constructs such as `if`, `for`, or `switch` statements.

---

## 6. Book Rules

The thesis extension of this project focuses on rules derived from _100 Go Mistakes and How to Avoid Them_ by Teiva Harsanyi. The rationale for selecting or eliminating each rule is documented in `RULE-SELECTION-PROCESS.md`.

- **#1 Unintended variable shadowing**
  Detects variables redeclared with `:=` in an inner scope that shadow a variable from an outer scope, which compiles cleanly but can produce nil-related runtime errors.

- **#8 `any` says nothing**
  Flags functions that accept or return `any`, which bypasses static type checking in a language specifically designed for it.

- **#9 Being confused about when to use generics**
  Warns when a generic type parameter is constrained to a single method call, suggesting that a concrete type would be clearer and more direct.

- **#10 Not being aware of the possible problems with type embedding**
  Flags embedded mutexes in structs, which unintentionally expose `Lock`/`Unlock` as part of the public API.

- **#13 Creating utility packages**
  Warns about package names that convey no information about their contents — `utils`, `common`, `shared`, `helpers`, etc.

- **#14 Ignoring package name collisions**
  Detects variable or parameter declarations whose name matches an imported package name, making that package inaccessible in the enclosing scope.

- **#18 Neglecting integer overflows**
  Detects constant assignments and declarations where a literal value exceeds the range of the declared integer type.

- **#21 Inefficient slice initialization**
  Flags `make([]T, 0)` without a capacity argument when the slice is immediately appended to in a loop, causing unnecessary reallocations.

- **#22 Being confused about nil vs. empty slices**
  Flags `[]T{}` initializations and recommends `var s []T` instead, unless a non-nil empty slice is explicitly required.

- **#23 Not properly checking if a slice is empty**
  Flags `s == nil` comparisons on known slice variables and recommends `len(s) == 0`, which handles both nil and empty slices correctly.

- **#24 Not making slice copies correctly**
  Detects `copy(dst, src)` calls where the destination slice has zero length (nil or `make([]T, 0)`), which means no elements are actually copied.

- **#25 Unexpected side effects using slice append**
  Flags `append(s[low:high], ...)` where the two-index subslice may share the original backing array, causing silent mutations to the parent slice.

- **#30 Ignoring the fact that elements are copied in range loops**
  Flags field assignments on the value variable of a range loop (`v.Field = x`), which modifies only a copy of the element and has no effect on the original slice.

- **#32 Ignoring the impact of using pointer elements in range loops**
  Flags `&v` inside a range loop body where `v` is the loop value variable. The variable has a single fixed address throughout the loop, so all stored pointers end up referencing the same (last) element.

- **#36 + #37 String byte vs rune confusion**
  Combines two related mistakes: `len(s)` on a byte-converted string returns the number of bytes, not the number of Unicode characters (runes); and using `s[i]` inside a `for i := range s` loop yields a byte, not a rune. The linter flags both patterns and suggests `utf8.RuneCountInString` and the range value variable respectively.

---

## 7. References

- [Tree-sitter](https://github.com/tree-sitter/tree-sitter)
- Harsanyi, T. (2022). _100 Go Mistakes and How to Avoid Them_. Manning Publications.
