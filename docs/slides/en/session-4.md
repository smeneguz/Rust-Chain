---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 4

Errors, generics, traits, and lifetimes

---

## Error Handling

Normally, when an error occurs at runtime, a program written in Rust _panics_ and terminates.

Although _panics_ can be triggered by programming errors, such as accessing an invalid index in an array, it is possible to trigger a _panic_ manually with the `panic!` macro:

```rust
fn main() {
    panic!("Something went wrong!");
}
```

---

## Error Handling

Since a _panic_ normally terminates the program and certain errors are recoverable, it is often possible to handle errors in a more elegant way.

Rust provides an error-handling mechanism based on the `Result` enum, which represents the result of an operation that may or may not succeed.

`Result` is defined as follows:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

---

## Error Handling

The file-opening operation `File::open`, for example, returns a `Result` that can be `Ok` if the file was opened successfully or `Err` if an error occurred:

```rust
use std::fs::File;

fn main() {
    let file = File::open("file.txt");

    let result = match file {
        Ok(file) => file,
        Err(e) => panic!("Error opening file: {:?}", e),
    };
}
```

---

## Error Handling

Typically, operations do not take place inside the `main` function but inside other functions, from which one wants to propagate the error to the calling function.

```rust
fn read_file(filename: &str) -> Result<File, std::io::Error> {
    let file = File::open(filename);

    match file {
        Ok(file) => Ok(file),
        Err(e) => Err(e)
    }
}
```

---

## Error Handling

Rust provides the `?` operator, which makes it possible to propagate errors more concisely:

```rust
use std::{fs::File, io::Read};

fn read_file_content(filename: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(filename)?;

    let mut content = String::new();
    file.read_to_string(&mut content)?;

    Ok(content)
}
```

Functions that use the `?` operator must return a `Result` or an `Option`, otherwise the compiler will generate an error.

---

## Error Handling

Operations that return a `Result` can be chained together with the `?` operator:

```rust
fn read_file_content(filename: &str) -> Result<String, std::io::Error> {
    let mut content = String::new();
    File::open(filename)?.read_to_string(&mut content)?;

    Ok(content)
}
```

---

## Error Handling

The `?` operator can only be used in functions that return a `Result` or an `Option`.

If it is used in a function that returns a different type, the compiler will generate an error, and the error must then be handled manually, for example through pattern matching.

---

## Error Handling

Using the `?` operator with an `Option` is similar to using it with a `Result`, but in this case there is no need to specify the error type:

```rust
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
```

In this case, if the value returned by `next()` is `None`, the function will return `None` without generating an error; otherwise, execution will continue normally.

---

## Generics

As in other languages, Rust makes it possible to define generic functions and structures that can operate on different data types.

A generic is useful for representing behavior that can be applied to multiple data types, without having to duplicate the code for each type.

---

## Generics

The `identity` function, for example, returns the value passed as a parameter. Since the type of the parameter is not known in advance, a version of the function would have to be implemented for each possible type:

```rust
fn identity_i32(x: i32) -> i32 {
    x
}

fn identity_f64(x: f64) -> f64 {
    x
}

fn identity_string(x: String) -> String {
    x
}
```

---

## Generics

Thanks to generics, it is possible to define a single function that accepts a parameter of a generic type:

```rust
fn identity<T>(x: T) -> T {
    x
}
```

---

## Generics

Generics can also be used with structs:

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1.0, y: 2.0 };
    let p3 = Point { x: 1, y: 2.0 }; // Error!
}
```

---

## Generics

If a generic needs more than one generic type, these can be separated by a comma in the definition of the generic:

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let p1 = Point { x: 1, y: 2.0 };
    let p2 = Point { x: 1.0, y: 2 };
}
```

---

## Generics

As already seen, generics are also widely used in enums:

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

---

## Generics

As with functions, generics can also be used in the implementation of methods:

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

---

## Generics

The use of generics also makes it possible to impose constraints on the implementation of methods, making them available only for certain data types:

```rust
impl Point<f32> {
    fn distance(&self, other: &Point<f32>) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}
```

---

## Traits

**Traits** are a way to define behaviors common to different data types. A trait is similar to an interface in other programming languages and makes it possible to define methods that can be implemented by different types.

A trait can be defined with the `trait` keyword, followed by the name of the trait and the methods it must implement:

```rust
trait Shape {
    fn area(&self) -> f64;
}
```

---

## Traits

After a trait has been defined, it can be implemented for a specific type with the `impl` keyword:

```rust
struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }
}

fn main() {
    let circle = Circle { radius: 5.0 };
    println!("Area: {}", circle.area());
}
```

---

## Traits

A trait can also have a default implementation for its methods, which can be overridden by specific implementations:

```rust
trait Shape {
    fn area(&self) -> f64 {
        0.0
    }
}
```

---

## Traits

A trait can be used as a function parameter, making it possible to write generic functions that can operate on different data types:

```rust
fn print_area(shape: &impl Shape) {
    println!("Area: {}", shape.area());
}
```

---

## Traits

The use of traits as parameters can also be expressed in extended form through generics:

```rust
fn print_area<T: Shape>(item: &T) {
    println!("Area: {}", item.area());
}
```

This syntax is known as _trait bound_.

---

## Traits

The _trait bound_ syntax can also be applied to multiple traits, separating each trait with a `+`:

```rust
fn print_area<T: Shape + Debug>(item: &T) {
    println!("Area: {}", item.area());
}
```

---

## Traits

In certain situations, to make the code more readable, the `where` construct can also be used:

```rust
fn print_area<T>(item: &T)
where
    T: Shape + Debug,
{
    println!("Area: {}", item.area());
}
```

---

## Traits

Just as a trait can be implemented for a specific type, it is also possible to specify the use of an implementation by constraining it only to one or more traits through generics.

---

## Traits

```rust
struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        // ...
    }
}
```

---

## Lifetimes

**Lifetimes** are a fundamental concept in Rust that makes it possible to manage the duration of references and to guarantee memory safety.

A lifetime is a period of time during which a reference is valid and can be used. Rust uses lifetimes to guarantee that references are not used after the value they point to has been deallocated.

---

## Lifetimes

```rust
fn longest(s1: &str, s2: &str) -> &str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}
```

In this example, the `longest` function returns a reference to a string, but it is not possible to determine _at compile time_ whether the returned reference is to `s1` or to `s2`.

---

## Lifetimes

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = String::from("World");

    let result = longest(&s1, &s2);
    println!("Longest: {}", result);
}
```

In a situation like this, there would be no problems, since both references would be valid until the end of the `main` function, but the compiler cannot apply this rule in general.

---

## Lifetimes

```rust
fn main() {
    let s1 = String::from("Hello");
    let result: &str;

    {
        let s2 = String::from("World!");
        result = longest(&s1, &s2);
    }

    println!("Longest: {}", result);
}
```

In this case, the compiler cannot guarantee that `result` is valid, since `s2` is no longer in scope when its reference is used through `result`.

---

## Lifetimes

To guarantee that the returned reference is always valid, and to prevent a function like `longest` from being used in situations where the reference might go out of scope, it is necessary to specify a lifetime. Code that violates this rule does not compile.

A lifetime tells Rust what the duration of a reference is, and correlates the durations of multiple references.

---

## Lifetimes

```rust
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}
```

Written this way, the function specifies that the returned value stays valid as long as both references passed as arguments do. The compiler can thus guarantee that the returned reference is always valid.

---

## Lifetimes

**Warning**: lifetimes have no influence on the actual duration of data or on its scope; they are simply an indication that the compiler uses to guarantee memory safety.

Lifetimes are not a runtime concept, but only a compile-time concept. They do not affect the performance of the program and do not require any additional overhead.

---

## Lifetimes

To allow a struct to contain references, a lifetime must be specified for each reference contained in the struct:

```rust
struct Book<'a> {
    title: &'a str,
}
```

This guarantees that the struct cannot exist longer than the lifetime of the reference contained in it.

---

## Open questions

The tools of the language are now sufficient to begin building the project. Still to be addressed:

- The components that make up a blockchain;
- The cryptographic primitives on which they are based.
