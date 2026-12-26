# What i learned in Rust

this will be my reference for rust in future

---

## contents

- [ ] [rust program basics](#rust-program-basics)
  - [ ] [anatomy of rust program](#anatomy-of-rust-program)
  - [ ] [compilation and execution](#compilation-and-execution)
- [ ] [hello, cargo](#hello-cargo)
  - [ ] [creating project with cargo](#creating-project-with-cargo)
  - [ ] [building and runing a cargo project](#building-and-runing-a-cargo-project)
  - [ ] [building for release](#building-for-release)
- [ ] [programming a gussing game](#programming-a-gussing-game)

- [ ] [common concepts](#common-concepts)
- [ ] [ownership](#ownership)

---

## Rust Program Basics

A pogram that prints `hello world`.

```rust

fn main() {
    println!("Hello, world!");
}

```

For compiling the rust file `rustc <file name>` is used and the binary is
created after the compilation as `<file_name>` which can be executed as
`./<file_name>`

### Anatomy of Rust Program

With ref. to _above_ program, these are the pieces of puzzel:

```rust
fn main() {

}
```

These lines define the function `main`, the **first code** that runs in every
executable rust program. The above accepts no parameters, and returns nothing.
If there were parameters, they would go within `()`.

The funciton body is wrapped `{}`. Rust _requires_ curly braces arround all
function bodies.

> [!NOTE] `rustfmt` -> official rust formatter included with standard rust
> distribution as `rustc` is.

The body hold the following code: `println!("Hello, world");`

This prints text on to the screen. There are**three details** to notice

1. `println!` is a Rust **macro**. Has it been a funciton it would have been
   just `println`, without that `!`,

   > [!NOTE] **Macros** are a way to wirte a code that generates code to extend
   > Rust Syntax
   >
   > For now `!`, means that its calling a macro not a function and that macros
   > doesn't alwase follow rust syntax.

2. We see the `Hellow, World` string we pass that as an argument to `println!`
   and the string is printed on the screen

3. We end with `;`, which means that the expression is over and next is ready to
   begin

### Compilation and Execution

Before running a rust program, it must be compiled which can be done with the
rust compiler `rustc`, command and passingit the name of the source file,

`$ rustc main.rs`

Rusts outputs a binary executable. On **Linux** and **macOS**, you will see

```shell
$ ls
main main.rs
```

```powershell
> dir /B %= the /B option says to only show the file names =%
main.exe
main.pdb
main.rs
```

On every machine the executable will have the same name as the source program,
on Windows it will have .exe extention and one more extra output `.pdb`,
containing debug information. The main can be run as:

```shell
$ ./main # or .\main if windows
Hello, World

```

> [!IMPORTANT] Rust is an **_aheah-of-time compiled_** language, which means we
> can compile a program and give it to some one else and they can run it, even
> without having Rust installed.
>
> If you give someoen a _.py_, _.rb_ or _.js_, they would need to have `python`,
> `Ruby` or `javascript` installed, but in those languages you need only one
> command to compile and run the program
>
> **_Every thing is a trade-off in language design_**

Large rust projects need `Cargo` tool.

> [!CHECK] Rust Program Basics completed.

---

## Hello, Cargo

Tool for mangaing dependencies and running code, this comes with the `Rust`
itself.

```shell
$ cargo --version
cargo 1.94.1 (29ea6fb6a 2026-03-24)
```

### Creating project with Cargo

```shell

$ cargo new somename
    Creating binary (application) `somename` package
```

This does all the _heavy-lifting_ for us, creating the rust `Cargo.toml`,
`main.rs` and also intialised a new Git repo.

**TOML** stands for _Tom's Obvious, Minimal Language_, configuration format for
Cargo and should look something like,

```toml

[package]
name = "somename"
version = "0.1.0"
edition = "2024"

[dependencies]

```

Contents of _Cargo.toml_ is genereted by `cargo new`

- `[package]`: means these are the configuration of the package. It contain
  **name**, **version**, **edition** of rust to use. These are required to run
  the rust project

- `[dependencies]`: or `crates` are the dependencies that the project requires.

### Building and runing a cargo project

Cargo can build, the project, for the first time, when compiled, a new file:
_Cargo.lock_ is created. This tracks version of dependencies in the project.

```shell
$ cargo build
   Compiling cli v0.1.0 (/Users/aritrasanyal/development/somename)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.68s
```

```shell
$ ../target/debug/somename
Hello, world!
```

`cargo run`, can directly compile and run the executable all in one command.

```shell
$ cargo run
    Finished `dev` profile [unoptimized + debugifo] target(s) in 0.06s
     Running `target/debug/somename`
Hello, world!
```

See `cargo run`, did not compile the project again, as there has been no change.

Cargo also provides, `cargo check`, which quickely checks your code to make sure
it compiles, but doesn't produce an executable:

```shell
❯ cargo check
    Checking somename v0.1.0 (/Users/aritrasanyal/development/somename)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
```

### Building for Release

When the project is finally ready for release: can use `cargo build --release`
to compile it with optimizations. This will create an execuatble in
_target/release_ insted of _target/debug_.

The optimizations will make you Rust code run faster, but turning them on
lengthens the time it takes the program to compile.

> [!SUMMARY]
>
> `cargo new` -> create a project
>
> `cargo build` -> build a project
>
> `cargo run` -> build and run project
>
> `cargo check` -> build project without binary. to check for errors.
>
> Insted of saving the result of the build in the same directory **Cargo**,
> stores it in the _target/debug_ directory.
>
> `cargo build --release` -> compile a optimised binary in _target/relase_

---

## Programming a Gussing Game

First hands on project will learn about `let, match`, associated funcitons and
all.

```rust
use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

`use std::io;`: its importing the `io` input/output library from `std`, standard
library.

> [!IMPORTANT]
>
> Rust has something called _prelude_, set of standard library that it brings
> into the scope of every program.

`let mut guess = String::new();`

This creates a variable to store user input, `mut`, means that the variable is
mutable.

```rust
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
```

**_Taking user input_** : This takes the user input, ie we are calling the
`stdin()`, fromt he `io` library.

`.read_line()` calls teh the input handle to get input. and we are passing
`&mut guess`, here `&` is refrence, mut is for tell its mutalbe and guess the
where its pointing to.

**_Handeling Potential Failure_** :

`read_line` puts whatever the user enters into the string we pass to it, but it
also returns a `Result` value.

This `Result` is an `enumeration`, often callend _enum_, which is a type of that
can be in one of multiple possible states. We call each possible state a
_variant._

`Result`'s variant are `Ok` and `Err`. The `Ok`, variant indicates teh operation
was successful, and it contains the successfully generated value. The
`Err`variant means the operation failed, and it returns what and how it failed.

`.expect("Failed to read line")`, this handels what happens if `Err` is returns.

**_Generating a Secret Number_**

Adding `rand` carte to the dependencies with `cargo add rand`.

```rust
use rand::prelude::*;
```

`prelude` contain the most commonly used parts of `rand`, crate.

```rust
 let secret_number = rand::rng().random_range(1..=100);
```

`rand` -> external crate, `rng()` -> constructor function, func in side `rand`.
`rand::rng()` -> cretes and returns a instance of `ThreadRng`.
`.random_range()`: is the method. `start..=end`: range expression, both side
inclusive

> [!NOTE] : Cargo has `cargo doc --open` or its alias `cargo d --open` this
> opens the documentation of the all the dependencies in the code.

**_Comparing the Guess_**

```rust
match guess.cmp(&secret_number) {
  Ordering::Less => println!("Too small!!"),
  Ordering::Greater => println!("Too big!!"),
  Ordering::Equal => println!("You Win!"),
}
```

There is a _problem_ with this, **guess** is a _String_ and _secret_number_ is
an _Integer_.

```rust
let guess: u32 = guess.trim().parse().expect("Pleaes type a number!");
```

This **code** will run for **once** and there will be **no second** try. For
that put it in in `loop` and add a break when the guess is correct.

```rust
    loop {
        // -- rest of the code
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!!"),
            Ordering::Greater => println!("Too big!!"),
            Ordering::Equal => {
                println!("You Win!");
                break;
            }
        }
    }

```

The **whole code** is as follows:

```rust
use rand::prelude::*;
use std::{cmp::Ordering, io};

fn main() {
    println!("Guess the number!");

    // creating a random number.
    let secret_number = rand::rng().random_range(1..=100);
    println!("{secret_number}");

    loop {
        println!("Please input your guess.");

        // Mutable variable for guess
        let mut guess = String::new();

        //Takes input
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // convert raw test to unsigned 32-bit integer
        // also handels the error
        // this is shadowing.

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        print!("You guess '{guess}' is ");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("\x1b[1;31mToo small!!\x1b[0m"),
            Ordering::Greater => println!("\x1b[1;31mToo Big!!\x1b[0m"),
            Ordering::Equal => {
                println!("\x1b[1;32mcorrect\x1b[0m");
                println!("You Win!");
                break;
            }
        }
    }
}
```

> [!TLDR]
>
> `loop` -> literal loop `match` -> matches with value `.cmp()` -> compares
> `Ordering` -> enum reprenting the result of `.cmp()`

---

## Common Concepts

### 1. **Variability and Mutability**

Variables are declared by `let`, by default, variables are **Non Mutable**, that
is they cant be changed. While declaring the variable adding `mut` makes them
**mutable**.

```rust
let x = 5;
x = 6;
// throws error[E0384]: cannot assign twice to immutable variable `x`

// this will not throw any error
let mut x = 55;
x = 4;

```

- **Declaring Constants**: Declared using `const`, and type _must_ be annotated.
  Can be in _any_ scope. And can _only_ be set to constant expressionand, _not_
  the result of a value that could only be compiled at runtime

  ```rust
  const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
  ```

- **Shadowing**: Declaring a new variable with same name as a previous variable.
  The 1st is _shadowed_ by the second.

  ```rust
    fn main() {
        let x = 5;
        println!("{x}");
        let x = x + 1;
        println!("{x}");

        {
            let x = x * 2;
            println!("Value in inner scope: {x}");
        }

        println!("The value of x is: {x}");
    }
  ```

  > [!NOTE] Using the `let` and _shadowing_ we can also change the type of the
  > shadwoed variable, like
  >
  > ```rust
  > let spaces = " ";
  > let spaces = spaces.len();
  > ```
  >
  > while something with `mut` will
  >
  > ```rust
  > let mut spaces = " ";
  > spaces = spaces.len();
  > ```
  >
  > This will through an error! `error[E0308]: mismatched types`

### 2. Data Types

Every thing in Rust has a _data type_, which tells rust which kind of data is
being specified, so that it knows _how_ to work with that data. There is **two**
main sub categories of data types, i.e. **Scalar** & **compound**.

#### 1. Scalar Data Types

The Scaler data types represents a single type. They main ones are **integers**,
**floating-point numbers**, **Booleans** and **characters**.

**_Integers:_** There are two types of it `i`, signed and `u`, unsigned along
with their bit size like 8,16,...,128 and architecture dependent. We can figure
out how much each one will store by

- **Signed**: $-(2^{n-1})$ to $2^{n-1}$
- **Unsigned**: 0 to $2^{n}$

Like an `u8` can store up to $2^{8}$, i.e. 0 to 255. or we can,

```rust
fn main() {
    // Signed
    // 8 bit
    println!("i8 min: {}", i8::MIN);
    println!("i8 max: {}", i8::MAX);
    // 16 bit
    println!("i16 min: {}", i16::MIN);
    println!("i16 max: {}", i16::MAX);
    // 32 bit
    println!("i32 min: {}", i32::MIN);
    println!("i32 max: {}", i32::MAX);
    // 64 bit
    println!("i64 min: {}", i64::MIN);
    println!("i64 max: {}", i64::MAX);
    // 128 bit
    println!("i128 min: {}", i128::MIN);
    println!("i128 max: {}", i128::MAX);
    // architecture dependent
    println!("isize min: {}", isize::MIN);
    println!("isize max: {}", isize::MAX);

    // Unsigned
    // 8 bit
    println!("u8 min: {}", u8::MIN);
    println!("u8 max: {}", u8::MAX);
    // 16 bit
    println!("u16 min: {}", u16::MIN);
    println!("u16 max: {}", u16::MAX);
    // 32 bit
    println!("u32 min: {}", u32::MIN);
    println!("u32 max: {}", u32::MAX);
    // 64 bit
    println!("u64 min: {}", u64::MIN);
    println!("u64 max: {}", u64::MAX);
    // 128 bit
    println!("u128 min: {}", u128::MIN);
    println!("u128 max: {}", u128::MAX);
    // architecture dependent
    println!("usize min: {}", usize::MIN);
    println!("usize min: {}", usize::MAX);
}
```

```shell
$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/cli`
i8 min: -128
i8 max: 127
i16 min: -32768
i16 max: 32767
i32 min: -2147483648
i32 max: 2147483647
i64 min: -9223372036854775808
i64 max: 9223372036854775807
i128 min: -170141183460469231731687303715884105728
i128 max: 170141183460469231731687303715884105727
isize min: -9223372036854775808
isize max: 9223372036854775807
u8 min: 0
u8 max: 255
u16 min: 0
u16 max: 65535
u32 min: 0
u32 max: 4294967295
u64 min: 0
u64 max: 18446744073709551615
u128 min: 0
u128 max: 340282366920938463463374607431768211455
usize min: 0
usize max: 18446744073709551615
```

Integer **literal** can have `_` as a visual separator ie, `1_000` and `1000`
are same or explicit mention like `56u8` which shows that it is an `u8`

| Numeric Literal  | Example     |
| ---------------- | ----------- |
| Decimal          | 98_222      |
| Hex              | 0xff        |
| Octal            | 0o77        |
| Binary           | 0b1111_0000 |
| Byte(`u8` only ) | b'A'        |

**_Floating-Point Type_:** Two primitive floating type `f32` and `f64`. The
default is `f64`, same speed and more precise. All floating point are signed.

```rust
fn main() {
    let x = 2.0; // f64
    let y: f32 = 3.0; //f32
}

```

**_Numeric Operator_:**

```rust
fn main() {
    println!("Addition {}", 5 + 10);
    println!("Subtraction {}", 23.5 - 22.1);
    println!("Multiplicaiton {}", 4 * 30);
    println!("Division: quotient {}", 56.7/32.2 );
    println!("Division: Turcated {}", -5 / 3 );
}
```

The output of is as follows

```rust
$ cargo run
   Compiling cli v0.1.0 (/Users/aritrasanyal/development/monkctl/cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s
     Running `target/debug/cli`
Addition: 5 + 10 =  15
Subtraction: 23.5 - 22.1 = 1.3999999999999986
Multiplicaiton: 4 * 30 120
Division: quotient: 56.7 / 32.2 =  1.7608695652173911
Division: Turcated: -5 / 3 = -1
```

**_Boolean Type_**: They are of _1 byte_ size or _8 bits_, can only contists of
`true` and `flase`

```rust
fn main() {
    let something = true;
    let not_something: bool = false;
}
```

**_Character Type_**: They are of _4 byte_. `char` is the most primitive
alphabetic type.

```rust
fn main() {
    let a_char = 'z';
    let another_char: char = 'ℤ';
    let yet_another_char_or_maybe_emoji = '🔥';
}
```

#### Compound Type

_Compound Types_ can group multiple ones into one type. Rust has two primitive
compound types: **Tuple Type** and **Array Type**.

**_Tuple Type ->()<-_**: A _general way_ of thorough in everything together into
one compound type. They are of **fixed length**, ie size _once_ decleraed. They
are **accessed** through their **indices**.

```rust
fn main() {
    let somethings: (i32, f64, u8) = (12, 69.96, 255);
    let (a, b, c) = somethings;
    println!("the tupel: {:?}", somethings);
    println!("{a},{b},{c}");
}
```

The tuple without any value has a **special** name **_Unit_**. Both of its value
and its corrosponding type, both are `()`. **Represents** empty value or empty
return type.

**_Array Type_**: Another way of collecting multiple values of same type and
fixed type. `[,,,]` written something like this. Array are useful when something
is to be stored on _heap_. A **Vector** is something which has a flexible size.

```rust
let months = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

```

**Arrays** can be initialised the above way or be specified and a short hand.

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
// initialise array with five 3s [3, 3, 3, 3, 3]
let a = [3; 5];

```

- **_Accessing_**: Array can be accessed with `[<index>]`.

```rust
use std::io;
fn main() {
    let a = [1, 2, 3, 4, 5];
    loop {
        println!("Enter an array index[enter 69 to excape]: ");
        let mut index = String::new();
        io::stdin()
            .read_line(&mut index)
            .expect("Failed to read line");
        let index: usize = match index.trim().parse() {
            Ok(69) => {
                println!("Exiting.");
                break;
            }
            Ok(num) => num,
            Err(_) => {
                println!("Error: Its not a number.");
                continue;
            }
        };
        let element = a[index];
        println!("The value is {element}");
    }
}

```

The output is as follows,

```shell
$ cargo run
   Compiling cli v0.1.0 (/Users/aritrasanyal/development/monkctl/cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.45s
     Running `target/debug/cli`
Enter an array index[enter 69 to excape]:
1
The value is 2
Enter an array index[enter 69 to excape]:
2
The value is 3
Enter an array index[enter 69 to excape]:

Error: Its not a number.
Enter an array index[enter 69 to excape]:
69
Exiting.

```

### 3. Function

Just your regular old funcitons, `main` is the entry point of rust. `fn` is used
to declare rust functions.

```rust
fn main() {
    println!("This is main");
    another_function();
}

fn another_function() {
    println!("This is from another function");
}

```

**_Parameters_**: Special variables that are a part of _functions signature_,
types of these must be specified.

```rust
fn main() {
    another_function(69)
    print_that(3, "something");
}

fn another_function(x: i32) {
    println!("This is from another function\n{x} is passed onto this.");
}

fn print_that(x: i32, label: &str) {
    println!("{x} is {label}");
}

```

**_Statement and Expressions_**: Rust is a **expression based language**, this
is an important distinction to understand.

- _Statement_ are instructions that preform some action and do not return any
  value.
- _Expression_ evaluate to resultant value.

```rust
fn main() {
    // this is a statement.
    let x = 6;

    // This will cause a syntax error.
    // let x = (let y = 3);

    let y = {
        let x = 2;
        x + 1
    };
    println!("The value is y is: {y}");
    /* This is an expression returning x + 1
      {
        let x = 2;
        x + 1
      };

    */
}

```

**_Functions with return types_**: _Need_ to mention **return type**, no need to
mention **name**. The type can be declared with a `->`. **Return**, can be done
with `return` (to return before the end) or not mentioning a `;` at the end of a
function.

```rust
use std::io;
fn main() {
    let input: i32 = {
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Couldn't read line");
        s.trim().parse().unwrap_or(0)
    };

    println!(
        "This is what returned from the function {:?}",
        function_which_returns_what_given(input)
    );
}

fn function_which_returns_what_given(x: i32) -> i32 {
    x
}

```

### Control Flow

**_`if` contiditon_**: what the hell do you think `if`, is? the **condition** in
`if` should alwase be a bool.

```rust
use std::io;
fn main() {
    let input: i32 = {
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Couldn't read line");
        s.trim().parse().unwrap_or(0)
    };

    if input < 5 {
        println!("Number is less than 5.");
    } else {
        println!("Number is more than 5.");
    }

    // WARN: It will cause: compile-time error.
    // if input {}

    // Nested if

    if input == 1 {
        println!("Number is 1");
    } else if input == 2 {
        println!("Number is 2");
    } else if input < 1 {
        println!("Number is less than 1");
    } else {
        println!("Number is more than 2");
    }
}

```

Using let in a `let` statement. We can do something line this,

```rust
println!("enter bool condition(true or false)\nshould the input be increased?");
let condition: bool = {
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Couldn't read line!");
    s.trim().parse().unwrap_or(false)
};

let input_copy = if condition { input + 1 } else { input };
println!("The input copy: {input_copy}");

// WARN: Both branches of if/else of types should be same.
// In this case both should be string or &str(string slice)
// let something = if condition {input} else {"well what can we do!"}

```

**_Repetatin with Loop_**: Rust has three kinds `loop`, `while`, `for`.

1. `loop`: This runs until explicitly told not to. We can label loops using a
   `'<loop_name>`

```rust
    // LOOP BASICS
    {
        let something: usize = {
            let mut init = 0;
            let something_to_multiply = 69;
            loop {
                if init == 9 {
                    break init * something_to_multiply;
                }
                init += 1;
            }
        };
        println!("Something is {something}");
    }

    // DISAMBIGUATING LOOP WITH LABEL
    {
        let mut count = 0;
        'outer: loop {
            println!("Count = {count}");
            let mut remaining = 10;
            loop {
                println!("Remaining = {remaining}");

                if remaining == 9 {
                    break;
                }
                if count == 2 {
                    break 'outer;
                }
                remaining -= 1;
            }
            count += 1
        }
        println!("End Count = {count}");
    }
```

2. `while`: The loop runs till the condition is true and calls `break`, when the
   condition falis.

```rust
// while basics
let mut something = 69;
let mut form_init = 0;
while something != 0 {
    form_init += 1;
    println!("While ran for {form_init} times.");
    something -= 1;
}
```

3. `for`: The loop runs for a condition like range(`..` for till the last and or
   `..=` range inclusive) over some collection.

```rust
// loop over a collection
{
    let some_array = [1, 2, 4, 5, 6];
    for elements_of_some_array in some_array {
        println!("The elements are: {elements_of_some_array}");
    }
}

// loop over a range
{
    let mut from_init = 0;
    for some_no_in_range in (1..4).rev() {
        from_init += 1;
        println!("This loop has run: {from_init} times");
        println!("The range current value is {some_no_in_range}");
    }
}
```

> [!QUESTION]
>
> I don't have a callout for practice but there was a question one so _hehe_.
>
> With all things learned from here build programs for: -[x] Converting
> temperatures between Fahrenheit and Celcius. -[x] Generate the nth Fibonacci
> number.
>
> I have done both in [this](./common_programming_concepts/).

---

## Ownership

**Ownwership** is Rust's most unique feature and has deep implications for rest
of the language. It enables rust to make memory safety guarantees without
needing a _garbage collector_, so it's important to understand _how
**ownership** works_

---

### What is Ownership?

_Ownership_ is a set of rules that govern how a _Rust_ program manages memory.

There are mainly **three** ways of managing memory:

1. A **garbage collection** regularly checks for _no-longer-used_ memory as the
   program runs.

1. An **Explicit** method of _allocating and deallocating_ memory by the
   programmer.

1. The **Rust approach**: managing memory through a system of ownership with a
   set of dules that compiler checks.

> **_The Stack and heap_**
>
> When a program _runs_ its virtual address space in _RAM_ is divided into
> multiple segments, **Text Segments`.text`**, **Data Segments`.data`**, **BSS
> Segment `.bss`**, **Heap**, **Stack** and **Memory-Mapped Region `mmap`**.
>
> Programmers **primarily** works with _stack and heap_. Both are part of memory
> available during _runtime_.
>
> **Stack:** A stack is a stack, a orderly stack _values_ get stored above the
> previous. The last one to enter get removed first, i.e., **_Last in first
> out_**. _Nothing_ can be _added_ or _removed_ form the middle. **Adding** data
> is called _pushing onto the stack_ and **removing** data is called _popping
> off the stack_.

---

### Ownership and Borrowing

- Every value has one owner.
- `&x` = **shared (read-only) borrow**. You let a function read x without giving
  it away.
- `&mut x` = **mutalbe (read & write) borrow**. You let a function modify `x`.
  (Only one `&mut` at a time).
- simple numbers like `u32` implement `Copy`, so passing them copies the number
  insted of moving it.

### Unsafe {...}

- Because I am dealing with Core Audio which is a C API, Rust can't verify its
  pointers. Calling any C function must sit inside an `unsafe {...}` block.
  **Must keep those block small**
