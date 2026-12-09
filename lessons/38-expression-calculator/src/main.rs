//! Binary entry point (`src/main.rs`) for Lesson 38: Expression Calculator.
//!
//! Keeps `main` thin by delegating all work to `l38_expression_calculator`,
//! returning `Result<(), String>` so I/O failures exit cleanly without
//! panicking.

use std::io;

use l38_expression_calculator::run_session;

fn main() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    run_session(&mut reader, &mut writer)?;
    Ok(())
}

// KEY TAKEAWAYS:
// - Splitting a compiler-like pipeline into lexer, parser, and evaluator keeps
//   every layer small, focused, and independently testable.
// - Recursive enums wrapped in `Box<Expr>` represent arbitrarily nested
//   expressions with a fixed stack size.
// - Recursive descent encodes operator precedence (`+`/`-` -> `*`/`/` -> unary
//   `-` -> parentheses/numbers) cleanly without magic tables.
// - Modeling failures with one `CalcError` enum implementing `Display` and
//   propagating via `?` eliminates panics on malformed user input or EOF.
