---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

# RustChain

## Dott. Ing. Gian Marco Toso

### Senior Software Engineer

#### info@gianmarcotoso.com

---

## Introduction

The purpose of the learning path is to build a blockchain in Rust. This goal will be reached through the study of certain fundamental concepts and their practical implementation.

---

## Session 1

Introduction to Rust

---

## What is Rust?

Rust is a systems programming language designed to be fast, safe, and concurrent. It was developed to address the safety and performance problems found in traditional programming languages such as C and C++.

---

## Main features of Rust

-   **Memory safety**: Rust uses a memory management system based on _ownership_ and _borrowing_ to prevent common errors such as _null pointer dereferencing_ and _buffer overflows_.
-   **Ecosystem**: Rust has a growing ecosystem, with a wide range of libraries and tools available through the _Cargo_ package manager.
-   **Tooling**: Rust offers advanced tools for debugging, testing, and dependency management, making development more efficient and productive.
-   **Documentation**: Rust has complete and well-structured documentation, which makes it easier for new developers to learn the language and its features.

---

## Hello, Rust!

```rust
fn main() {
    println!("Hello, Rust!");
}
```

A basic Rust program consists of a `main` function that is executed when the program starts. The `main` function is mandatory in every Rust program and represents the entry point of the program.

---

## Installing Rust

The recommended way to install Rust on a system is `rustup`. The instructions for installing `rustup` are available on the official Rust website, but installation is generally performed by running the following command:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Warning: a linker, such as `gcc` or `clang`, must be installed on the system in order to compile Rust programs.

---

## Installing Rust

After installing `rustup`, unless this has already happened, the environment (`.bashrc`, `.zshrc`, etc.) must be updated to include the `rustup` path, by adding the following line at the end of the file:

```bash
. "$HOME/.cargo/env"
```

For the changes to take effect, it is necessary to run the command:

```bash
source ~/.bashrc # or source ~/.zshrc depending on the shell in use
```

---

## Initializing a Rust project

To initialize a new Rust project, the `cargo new` command is used, followed by the name of the project. For example, to create a project named `hello_rust`, the command is:

```bash
cargo new hello_rust
```

This command creates a new folder named `hello_rust` with the basic structure of a Rust project, including the `Cargo.toml` and `src/main.rs` files.

---

## Structure of a Rust project

Every Rust project has a `Cargo.toml` file that contains information about the project, such as its name, version, and dependencies.

The `src` folder contains the source code of the project, with a `main.rs` file that contains the `main` function, and any other modules.

---

## Compiling and running

To compile and run a Rust project, the `cargo run` command is used inside the project folder. For example, to run the `hello_rust` project, the command is:

```bash
cargo run
```

This command compiles the project and runs it, showing the output in the console.

---

## Compiling and running

To compile the executable of the Rust project without running it, the `cargo build` command is used. For example, to compile the `hello_rust` project, the command is:

```bash
cargo build
```

The project can be compiled in debug mode or in release mode. To compile in release mode, the command is:

```bash
cargo build --release
```

This command generates a performance-optimized executable in the `target/release` folder.

---

## Exercise

-   Create a new Rust project named `hello_rust`.
-   Modify the `src/main.rs` file to print "Hello, Rust!".
-   Compile and run the project using the `cargo run` command.

---

## Variables

In Rust, variables are immutable by default. To declare a variable, the `let` keyword is used, followed by the name of the variable and the assigned value. For example:

```rust
let x = 5;
```

To declare a mutable variable, the `mut` keyword is used:

```rust
let mut x = 5;
x = 10;
```

---

## Data types

Rust supports several primitive data types, including:

-   **Integers**: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `i128`, `u128`
-   **Floating point**: `f32`, `f64`
-   **Booleans**: `bool`
-   **Characters**: `char`
-   **Strings**: `&str` (immutable string)
-   **Arrays**: `[T; N]`, where `T` is the element type and `N` is the length of the array
-   **Tuples**: `(T1, T2, ...)`, where `T1`, `T2`, ... are the types of the tuple elements

---

## Data types

There are also more complex data types that are part of the Rust standard library, such as:

-   **Vectors**: `Vec<T>`, a dynamic collection of elements of the same type
-   **HashMap**: `HashMap<K, V>`, a collection of key-value pairs
-   **Strings**: `String`, a dynamic collection of characters
-   **Options**: `Option<T>`, a type that can contain a value or be `None`
-   **Results**: `Result<T, E>`, a type that represents the result of an operation that can succeed or fail

---

## Exercise

Inside the `hello_rust` project, modify the `src/main.rs` file to declare some variables of different data types and print their values:

-   Define a 32-bit signed integer variable `x` with the value `10`.
-   Define a mutable 8-bit unsigned integer variable `y` with the value `5`.
-   Change the value of `y` to `20`.
-   Change the value of `y` to `-20`. What happens?
-   Define a boolean variable `is_active` with the value `true`.

Print the values of the variables using `println!`.

```rust
println!("x: {}", x);
```

---

## Functions

Rust, like many other languages, supports functions. Functions are defined using the `fn` keyword, followed by the name of the function, the parameters, and the return type.

```rust
fn add(x: i32, y: i32) -> i32 {
    x + y
}
```

---

## Functions

The `return` keyword is not necessary to return a value, because the last expression of a function is returned automatically as long as it does not end with a semicolon.

```rust
fn add(x: i32, y: i32) -> i32 {
    // Recommended: do not use return or a semicolon
    x + y
}
```

```rust
fn add(x: i32, y: i32) -> i32 {
    // Not recommended, but valid: use return and a semicolon
    return x + y;
}
```

---

## Exercise

Define the `add` function, which accepts two `u8` parameters and returns a `u8` value.

Invoke the function with the following parameters:

-   `5` and `10`;
-   `5` and `-5`; What happens?
-   `255` and `1`; What happens?

---

## Variable scope

In Rust, variables have a _scope_ that determines their visibility and duration. The _scope_ of a variable is the block of code in which the variable is valid and can be used.

```rust
fn main() {
    let x = 5; // x is valid inside main

    {
        let y = 10; // y is valid only inside this block
        println!("x: {}, y: {}", x, y);
    }

    // y is no longer valid here
    // println!("y: {}", y); // Error!
}
```

---

## Expressions

In Rust, expressions are constructs that return a value. A line of code that does not end with a semicolon is considered an expression and returns the result of its operation:

```rust
let x = {
    let y = 5;
    y + 1 // <-- Expression
};
```

---

## Expressions

Rust therefore distinguishes expressions from statements. Statements do not return a value and end with a semicolon:

```rust
let x = 5; // <-- Statement
```

This is an important and distinctive feature of Rust, which makes it possible to write more concise and readable code.

---

## Control flow

Rust supports the common control flow structures, such as `if`, `else`, `match`, `loop`, `while`, and `for`.

---

## `if` and `else`

```rust
let x = 5;

if x < 10 {
    println!("x is less than 10");
} else {
    println!("x is greater than or equal to 10");
}
```

`if` and `else` are used to execute conditional blocks of code. The condition must be a boolean expression.

---

## Exercise

Write the `check_number` function, which accepts two `i32` parameters and returns a string indicating whether the first number is greater than, less than, or equal to the second number.

---

## `match`

```rust
let x = 5;

match x {
    1 => println!("x is 1"),
    2 => println!("x is 2"),
    3 => println!("x is 3"),
    _ => println!("x is another number"),
}
```

`match` is a control flow construct that makes it possible to compare a value against several patterns and to execute the block of code that corresponds to the matching pattern. It is similar to a switch-case in other languages.

---

## `match`

_Pattern matching_ is a widely used feature of Rust, with which complex constructs can be created in a concise and readable way.

It will be explored in more detail during the rest of the course.

---

## `loop`

```rust
let mut i = 0;

let result = loop {
    if i >= 5 {
        break i;
    }

    println!("i is {}", i);

    i += 1;
};

println!("The result is {result}");
```

---

## `loop`

`loop` is a control flow construct that makes it possible to execute a block of code repeatedly until an exit condition is reached.

It can be interrupted using the `break` keyword and can return a value, which can be bound to a variable.

---

## `while`

```rust
let mut i = 0;

while i < 5 {
    println!("i is {}", i);
    i += 1;
}
```

`while` is a control flow construct that makes it possible to execute a block of code while a condition is true. The condition must be a boolean expression and the block of code is executed repeatedly until the condition becomes false.

---

## `for`

```rust
let numbers = [1, 2, 3, 4, 5];

for number in numbers {
    println!("The number is {}", number);
}
```

`for` is a control flow construct that makes it possible to iterate over a collection, such as an array or a vector.

---

## Ranges of values

A range of values can be defined using the `..` operator:

```rust
let range = 1..5; // Includes 1, 2, 3, 4, but not 5
```

Using the `..=` operator, the final value can also be included:

```rust
let range = 1..=5; // Includes 1, 2, 3, 4, 5
```

The value returned by these operators is a `Range` and a `RangeInclusive` respectively, which can be used in a `for` loop or in other operations.

---

## Exercise

Write a `count` function that receives a `u8` parameter and prints the numbers from `0` to that number.

Solve the exercise 3 times, using first a `while` loop, then a `loop` loop, and finally a `for` loop.

---

## The `String` type

In Rust, the `String` type is a dynamic collection of characters. It is a data type that can be modified and has a variable length. Unlike the `&str` type, which is an immutable string, `String` makes it possible to modify the content of the string.

```rust
let mut s = String::from("Hello");
s.push_str(", World!"); // Appends a string to the end
println!("{}", s); // Prints "Hello, World!"
```

---

## The `String` type

-   The `String` type is dynamically allocated, which means that memory is managed automatically by Rust. It represents a _dynamic_ string that can grow and shrink based on the operations performed on it;
-   The `&str` type is a reference to an immutable sequence of characters. It is often used to refer to string literals or to portions of strings (slices).

---

## The `String` type

A `String` can be created from a `&str` string using the `String::from` function:

```rust
let s = String::from("Hello, Rust!");
```

A `String` can also be transformed into a `&str` through coercion:

```rust
let s = String::from("Hello, Rust!");
let s_ref: &str = &s; // Coercion from String to &str
```

---

## Exercise

Write the `greet` function, which accepts a `String` parameter and prints a greeting message `Hello, <name>!`, where `<name>` is the value of the string passed as a parameter.

---

## Open questions

The programs written so far use simple values and functions. The following topics remain to be addressed:

- The way in which Rust manages memory without a garbage collector;
- The definition of custom data types.
