# Lesson 43: Serialization

> **What you'll learn:** deriving `Serialize` and `Deserialize` with `serde`, saving and loading structured JSON with `serde_json` and `BufWriter`/`BufReader`, keeping file formats backward-compatible with `#[serde(default)]` and `skip_serializing_if`, and handling malformed JSON cleanly.
>
> **Before you start:** [Lesson 28: Contact Book](28-contact-book.md), [Lesson 40: Error Types](40-error-types.md), and [Lesson 42: Files and I/O](42-files-and-io.md).

In [Lesson 28](28-contact-book.md) our contact book lost every entry the moment
the program exited. To persist structured Rust types on disk -- and read them
back safely later -- we turn them into a standard format such as JSON
(**serialization**) and parse them back into typed structs and enums
(**deserialization**).

## `serde` and `serde_json`

The Rust ecosystem splits serialization cleanly into two layers:

- **`serde`** ([docs.rs/serde](https://docs.rs/serde)) defines the format-neutral
  `Serialize` and `Deserialize` traits and, with `features = ["derive"]`,
  generates implementations at compile time without runtime reflection.
- **`serde_json`** ([docs.rs/serde_json](https://docs.rs/serde_json)) translates
  any `Serialize`/`Deserialize` type to and from JSON text or I/O streams
  (`to_string_pretty`, `from_str`, `to_writer_pretty`, `from_reader`).

Why not format JSON strings by hand? Proper string escaping (quotes,
backslashes, Unicode control characters), nested arrays and objects, and
accurate line-and-column error reporting on corrupted input are easy to get
subtly wrong. `serde` + `serde_json` handles all of them automatically.

## Evolving Your File Format Safely

Real data files outlive one version of your program. Two `serde` attributes
make schema changes painless:

```rust,noplayground
#[serde(default)]
pub favorite: bool,

#[serde(default, skip_serializing_if = "Option::is_none")]
pub notes: Option<String>,
```

- `#[serde(default)]` fills in `Default::default()` (`false`, `None`, empty
  `Vec`) when loading an older JSON file that predates the new field.
- `#[serde(skip_serializing_if = "Option::is_none")]` omits `null` fields from
  output so saved JSON stays compact and readable.
- Storing contacts in a `Vec<Contact>` (or `BTreeMap`) instead of a `HashMap`
  keeps serialized output deterministic across runs so files diff cleanly.

## Full Source

```rust,noplayground
{{#include ../../lessons/43-serialization/src/main.rs}}
```

## Run It

Run the built-in save/load round-trip demo:

```sh
cargo run -p l43-serialization
```

You should see:

```text
=== 1. Serializing ContactBook to pretty JSON ===
{
  "version": 1,
  "contacts": [
    {
      "name": "Ada Lovelace",
      "phone": "555-0101",
      "email": "ada@analytical.org",
      "favorite": true,
      "notes": "First programmer"
    },
    {
      "name": "Grace Hopper",
      "phone": "555-0102",
      "email": "grace@compiler.org",
      "favorite": false
    }
  ]
}

=== 2. Saving and reloading from disk ===
round-trip matched: true (2 contacts)

=== 3. Backward-compatible defaults on older JSON ===
legacy contact: Alan Turing (favorite=false, notes=None)
```

You can also load the sample contact book from disk:

```sh
cargo run -p l43-serialization -- lessons/43-serialization/samples/contacts.json
```

## Check Yourself

<!-- course:quiz 43-serialization -->

## Try It Yourself

### Exercise 1: JSON Round-Trip with `serde`

Implement `to_json(book: &Book) -> Result<String, serde_json::Error>` and
`from_json(raw: &str) -> Result<Book, serde_json::Error>` for `Book`:
- `to_json` formats `book` using `serde_json::to_string_pretty`.
- `from_json` parses JSON text back into a `Book`, applying `#[serde(default)]`
  so missing `tags` default to an empty `Vec` and missing `notes` default to `None`.

<!-- course:exercise 43-serialization/1-json-round-trip -->

### Exercise 2: Rename Fields and Tag Enums with `serde`

Implement `parse_event(raw: &str) -> Result<AuditEvent, serde_json::Error>`
and `serialize_event(event: &AuditEvent) -> Result<String, serde_json::Error>`:
- `AuditEvent` uses `#[serde(tag = "kind", rename_all = "snake_case")]` so
  JSON looks like `{"kind":"login","user_id":7}` or
  `{"kind":"logout","user_id":7,"reason":"timeout"}`.

<!-- course:exercise 43-serialization/2-serde-attributes -->

### Exercise 3: Save and Load JSON Files with Missing-File Default

Implement `save_notes(path: &Path, notes: &[Note]) -> anyhow::Result<()>`
and `load_notes_or_empty(path: &Path) -> anyhow::Result<Vec<Note>>`:
- `save_notes` writes pretty JSON via `BufWriter`, adds a trailing newline,
  and explicitly calls `flush()`.
- `load_notes_or_empty` returns `Ok(Vec::new())` if `path` does not exist
  (`io::ErrorKind::NotFound`), reads and parses JSON via `BufReader` if it
  exists, and returns an `Err` with context if the file exists but contains
  invalid JSON.

<!-- course:exercise 43-serialization/3-json-file-store -->
