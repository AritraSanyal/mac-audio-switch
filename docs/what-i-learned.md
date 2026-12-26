# What I learned from This Project

## Lesson 1: Ownership & Moves

### The 3 Rules of Ownership

1. Every value has **one owner** (a variable).
2. Assigning a value to another variable (or passing it to a function) **moves**
   ownership to the new owner. The old variable becomes invalid.
3. When the owner goes out of scope (`}`), Rust automatically frees its memory.

### `Copy` vs Move

- **Stack / `Copy` types** (`u32`, `i32`, `bool`, etc.): cheap to duplicate, so
  Rust **copies** them instead of moving. Both variables stay valid.
- **Heap types** (`String`, `Vec<T>`, etc.): **move** by default. Only the new
  owner is valid afterward.

```rust
// Compiles: u32 is Copy
let a: u32 = 86;
let b = a;
println!("{a} {b}");

// Fails: String moved from `a` to `b`, so `a` is no longer valid
let a = String::from("AirPods");
let b = a;
println!("{a} {b}");
```

## Lesson 2: Borrowing (`&` vs `&mut`)

Borrowing lets you use a value _without_ moving/taking ownership of it.

### The Borrowing Rules

- **`&x`** (immutable / shared borrow): read-only. You can have **many** `&x` at
  the same time.
- **`&mut x`** (mutable / exclusive borrow): read + write. You can only have
  **one** `&mut x` at a time, and **no** `&x` active at the same time.
- **`*r`** (dereference): follows a reference to get the value inside.

```rust
// Fails: can't have an immutable borrow (`r1`) and
// a mutable borrow (`r2`) active at the same time
let mut name = String::from("IEM");
let r1 = &name;
let r2 = &mut name;
println!("{r1} {r2}");
```

> If r1 had been printed before creating r2, it would have been compiled

### How this connects to `mac-audio-switch`

- `&address` → Core Audio only needs to **read** the
  `AudioObjectPropertyAddress`.
- `&mut data_size` → Core Audio needs to **write** the byte count into
  `data_size`.
- `for &id in &device_ids` → borrow the `Vec` (`&device_ids`) so it isn't
  moved/consumed, and unwrap each `&u32` into a plain `u32` (`&id`).


## Lesson 3: Structs, `Option`, `Result`, and `match`

### Structs & `#[derive(Debug)]`

Group related fields under one type:

```rust
#[derive(Debug)] // needed to print with `{:?}` or `{:#?}`
struct AudioDevice {
    id: u32,
    name: String,
}
```

- Rust uses `snake_case` for variables and `PascalCase` for struct names.
- Field access (`device.id`) goes **after** the format string:
  `println!("{} {}", device.id, device.name);` (not `{device.id}`).

### `String` vs `&str`

- **`"IEM"` (`&str`)**: borrowed string slice baked into the binary
  (read-only, fixed size).
- **`String`**: owned, growable string on the heap (created with
  `String::from("IEM")`, `"IEM".to_string()`, or `"IEM".into()`).

### Array `[T; N]` vs `Vec<T>` vs Slice `&[T]`

- **Array `[T; N]`**: fixed length known at **compile time** (stack).
- **Vector `Vec<T>`**: dynamic length decided at **runtime** (heap) — needed
  when you don't know how many audio devices are connected.
- **Slice `&[T]`**: a borrowed view into either a `Vec` or an array (great for
  function parameters).

### `Option<T>` + `match` (replaces `null`)

- `Some(value)` when a value exists, `None` when it doesn't.
- `match` forces you to handle **both** cases at compile time.
- `.iter().find(|d| ...)` returns `Option<&AudioDevice>` directly — no `;`
  after it so the result is returned!

```rust
fn find_by_id(devices: &[AudioDevice], target_id: u32) -> Option<&AudioDevice> {
    devices.iter().find(|device| device.id == target_id)
}
```

### `Result<T, E>` + `match` (error handling)

- `Ok(value)` on success (`Ok(())` when there is no return value, only "it
  worked").
- `Err(err)` on failure.

```rust
fn check_status(status: i32) -> Result<(), String> {
    match status {
        0 => Ok(()),
        code => Err(format!("Core Audio error: {code}")),
    }
}
```

### Key Habit: Expression vs Statement (the `;` trap)

In Rust, a block or function returns its **last expression without a
semicolon**. Adding `;` turns it into a statement that discards the value and
returns `()`.
