# Lesson 46: To-Do App

> **What you'll learn:** laying out a real Rust CLI crate across focused modules (`model`, `storage`, `cli`, `lib`, `main`, and `tests/`), combining `clap` subcommands, `thiserror` domain errors, `anyhow` I/O context chains, `serde_json` persistence, and end-to-end integration tests.
>
> **Before you start:** [Lesson 39: Testing](39-testing.md), [Lesson 40: Error Types](40-error-types.md), [Lesson 41: Command-Line Arguments](41-command-line-arguments.md), [Lesson 42: Files and I/O](42-files-and-io.md), and [Lesson 43: Serialization](43-serialization.md).

This Part 5 project brings every tool you learned in Lessons 39-45 together into
a real, shippable command-line application: a persistent to-do manager with
subcommands (`add`, `list`, `done`, `remove`, `clear-done`), JSON storage,
structured errors, and automated integration tests.

## Crate Architecture

```text
lessons/46-todo-app/
├── Cargo.toml             # anyhow, clap, serde, serde_json, thiserror
├── src/
│   ├── model.rs           # Task, Priority, TodoStore, and thiserror TodoError
│   ├── storage.rs         # BufReader/BufWriter JSON load/save + anyhow context
│   ├── cli.rs             # clap #[derive(Parser)] + #[derive(Subcommand)]
│   ├── lib.rs             # execute(&Cli, &mut impl Write) + unit tests
│   └── main.rs            # thin entry point returning ExitCode
└── tests/
    └── cli_workflow.rs    # end-to-end integration tests on real temp files
```

Notice why this layout scales so cleanly:

- **`model.rs`** knows nothing about files or stdout, so domain rules
  (non-empty titles, monotonic IDs that are never reused after removal,
  `TodoError::AlreadyDone`) are tested in microseconds.
- **`storage.rs`** treats `io::ErrorKind::NotFound` as an empty store while
  surfacing corrupt JSON or permission errors with the exact file path.
- **`cli.rs`** uses `#[derive(Subcommand)]` so each action (`todo add`,
  `todo list --pending`, `todo done 1`) has its own typed arguments and
  generated `--help` documentation.
- **`lib.rs`** exposes `execute(&Cli, &mut impl Write) -> anyhow::Result<()>` so
  `tests/cli_workflow.rs` drives every command end-to-end against real temp
  files on Linux, macOS, and Windows.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/src/lib.rs}}
```

### `src/model.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/src/model.rs}}
```

### `src/storage.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/src/storage.rs}}
```

### `src/cli.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/src/cli.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/src/main.rs}}
```

### `tests/cli_workflow.rs`

```rust,noplayground
{{#include ../../lessons/46-todo-app/tests/cli_workflow.rs}}
```

## Run It

Inspect the bundled sample task file (read-only):

```sh
cargo run -p l46-todo-app -- --file lessons/46-todo-app/samples/tasks.json list
```

You should see:

```text
[ ] #1 (high) Write integration tests
[x] #2 (normal) Pin workspace dependencies
[ ] #3 (low) Update README examples
```

Try creating and managing your own temporary task file:

```sh
cargo run -p l46-todo-app -- --file my-tasks.json add --priority high "Finish Part 5"
cargo run -p l46-todo-app -- --file my-tasks.json list
cargo run -p l46-todo-app -- --file my-tasks.json done 1
cargo run -p l46-todo-app -- --file my-tasks.json clear-done
```

Run all unit and end-to-end integration tests with:

```sh
cargo test -p l46-todo-app
```

## Check Yourself

<!-- course:quiz 46-todo-app -->

## Try It Yourself

### Exercise 1: Monotonic To-Do Store Operations

Implement `TodoList::add`, `TodoList::complete`, `TodoList::remove`, and
`TodoList::pending_count`:
- `add` trims `title`, rejects blank titles with `ListError::EmptyTitle`,
  assigns monotonically increasing IDs starting at `1` (never reusing IDs
  after removal), and returns the newly assigned ID.
- `complete` marks the task `done = true`, returning `ListError::NotFound`
  or `ListError::AlreadyDone` on error.
- `remove` deletes the task with `id` or returns `ListError::NotFound`.
- `pending_count` returns the number of tasks where `done == false`.

<!-- course:exercise 46-todo-app/1-todo-store-ops -->

### Exercise 2: Dispatch `clap` Subcommands

Implement `summarize_command(cli: &TaskCli) -> String`:
- For `TaskAction::Add { title }`, return `"add:{title}"`.
- For `TaskAction::Done { id }`, return `"done:{id}"`.
- For `TaskAction::List { all }`, return `"list:all"` when `all` is `true`
  and `"list:pending"` when `all` is `false`.

<!-- course:exercise 46-todo-app/2-clap-subcommands -->

### Exercise 3: Filter and Prioritize Tasks

Implement `prioritized_view(tasks: &[Task], only_pending: bool, min_priority: Priority) -> Vec<&Task>`:
- Keep tasks whose `priority >= min_priority` and (when `only_pending` is
  `true`) whose `done == false`.
- Sort the resulting references with highest `priority` first (`High`, then
  `Normal`, then `Low`), breaking ties by ascending `id`.

<!-- course:exercise 46-todo-app/3-filtered-task-view -->
