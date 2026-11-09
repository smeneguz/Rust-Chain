---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 3

Enums, modules, and collections

---

## Enums

**Enums** (enumerations) are a way to define a type that can take one of several possible values. Enums are useful when a limited set of values needs to be represented.

They can be used to represent states, events, or any other kind of data that can have a finite number of variants.

---

## Enums

```rust
enum Direction {
    North,
    South,
    East,
    West,
}

fn main() {
    let north = Direction::North;
    let south = Direction::South;
}
```

---

## Enums

It is often necessary to associate data with the use of an enum. For example, a speed might need to be associated with the direction. One possible approach is to use a struct:

```rust
struct Movement {
    direction: Direction,
    speed: u32,
}
```

---

## Enums

However, Rust allows data to be associated directly with an enum:

```rust
enum Direction {
    North(u32),
    South(u32),
    East(u32),
    West(u32),
}

fn main() {
    let north = Direction::North(10);
    let south = Direction::South(20);
}
```

---

## Enums

Associating data with an enum allows for more concise and readable code, without the need to create separate data structures for each variant of the enumeration.

In addition, each variant of an enum can have an associated value of a different type, which makes it possible to represent a wide range of data in a flexible and powerful way.

---

## Enums

```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    let v4 = IpAddr::V4(127, 0, 0, 1);
    let v6 = IpAddr::V6(String::from("::1"));
}
```

---

## Pattern Matching

When working with Enums, it is common to use pattern matching to handle the different variants.

Pattern matching makes it possible to compare a value against several patterns and to run the block of code that corresponds to the matching pattern.

---

## Pattern Matching

```rust
fn main() {
    let direction = Direction::North;

    match direction {
        Direction::North => println!("Going North"),
        Direction::South => println!("Going South"),
        Direction::East => println!("Going East"),
        Direction::West => println!("Going West"),
    };
}
```

---

## Pattern Matching

If the enum has variants with associated data, that data can be accessed inside the `match` block:

```rust
fn main() {
    let direction = Direction::North(10);

    match direction {
        Direction::North(speed) => println!("Going North at speed {}", speed),
        Direction::South(speed) => println!("Going South at speed {}", speed),
        Direction::East(speed) => println!("Going East at speed {}", speed),
        Direction::West(speed) => println!("Going West at speed {}", speed),
    };
}
```

---

## Pattern Matching

When a `match` block is used, all variants of the enum must be handled. If not all variants are handled, the compiler will generate an error.

However, it is possible to add a default condition that will receive all unhandled variants:

```rust
fn main() {
    let direction = Direction::North(10);

    match direction {
        Direction::North(speed) => println!("Going North at speed {}", speed),
        Direction::South(speed) => println!("Going South at speed {}", speed),
        _ => println!("Unknown direction"),
    };
}
```

---

## Exercise

-   Create an enum `Shape` that represents the geometric shapes `Circle` and `Rectangle`, with the appropriate fields for each shape.

-   Create an instance of `Shape` for a shape of your choice and use pattern matching to calculate and print the area of that shape to the screen.

---

## Pattern Matching

An alternative to the `match` block is an `if let` block, which makes it possible to handle only one specific variant of the enum:

```rust
fn main() {
    let direction = Direction::North(10);

    if let Direction::North(speed) = direction {
        println!("Going North at speed {}", speed);
    } else {
        println!("Unknown direction");
    }
}
```

---

## Exercise

Modify the previous exercise to use an `if let` block instead of the `match` block to calculate and print the area of the geometric shape.

---

## Packages and modules

Every Rust project can import external packages and define internal modules to organize its code.

External packages can be installed through the _Cargo_ package manager and can be used to extend the functionality of the project.

---

## Packages and modules

To add an external package to the project, it is necessary to modify the `Cargo.toml` file and add the desired dependency, or to use the `cargo add` command:

```bash
cargo add rand@0.8
```

---

## Packages and modules

Once the dependency has been added, it can be imported into the source code with the `use` keyword:

```rust
use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();
    let n: u32 = rng.gen_range(1..10);
    println!("Random number: {}", n);
}
```

---

## Packages and modules

It is also possible to use the functions and structures defined by an external package without importing them explicitly:

```rust
fn main() {
    let n: u8 = rand::random();
    println!("Random number: {}", n);
}
```

---

## Exercise

-   Install the `rand` package and use it to create a function that receives two unsigned integers and returns a random number between the two numbers.

-   Install the `chrono` package and use it to print the current date and time.

---

## Packages and modules

To define a module _internal_ to the project, the `mod` keyword is used, followed by the name of the module. Modules can be defined in the same file as the `main` function, or in separate files with the same name as the module.

```rust
mod my_module {
    pub fn my_function() {
        println!("Hello from my_module!");
    }
}

fn main() {
    my_module::my_function();
}
```

---

## Packages and modules

When the contents of a module are defined, their default visibility is `private`. To make those contents visible outside the module, they must be declared as `pub`.

This also applies to the _fields_ of a struct, which are `private` by default:

```rust
pub struct MyStruct {
    pub field1: String,
    field2: String, // private
}
```

---

## Packages and modules

To define a module in a separate file, it is necessary to create a new file with the same name as the module inside the `src` folder.

For example, to define a module named `my_module`, it is necessary to create a file named `my_module.rs` inside the `src` folder.

```rust
// filename: src/my_module.rs
pub fn my_function() {
    println!("Hello from my_module!");
}
```

---

## Packages and modules

Inside the `main.rs` file, the module can be declared with the `mod` keyword:

```rust
// filename: src/main.rs

mod my_module;

fn main() {
    my_module::my_function();
}
```

---

## Exercise

-   Create a module named `shapes` that contains the definitions of the `Circle` and `Rectangle` structs, with the methods to calculate the area of each shape.

-   Inside the `main.rs` file, declare the `shapes` module and use the structs defined in it to calculate and print the area of a circle and of a rectangle.

---

## Packages and modules

A module can also be defined inside another module. In this case, if the inner module is to be visible from the outside, it must be declared as `pub`:

```rust
// filename: src/my_module.rs
pub mod inner_module {
    pub fn inner_function() {
        println!("Hello from inner_module!");
    }
}

pub fn my_function() {
    println!("Hello from my_module!");
}
```

---

## Packages and modules

To define an inner module in a separate file, it is necessary to create a folder with the same name as the outer module and, inside it, a file named after the inner module:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");
}
```

---

## Packages and modules

The inner module must then be _declared_ inside the outer module:

```rust
// filename: src/my_module.rs

pub mod inner_module; // declares the inner module

pub fn my_function() {
    println!("Hello from my_module!");
}
```

---

## Packages and modules

To refer to an item in an inner module, its full path can be used:

```rust
// filename: src/main.rs

mod my_module;

fn main() {
    my_module::my_function();
    my_module::inner_module::inner_function();
}
```

---

## Packages and modules

From an inner module, an outer module can be accessed with the `super` keyword:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");

    super::my_function();
}
```

---

## Packages and modules

An outer module can also be referred to by its absolute path, starting from the root of the project with the `crate` keyword:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");

    crate::my_module::my_function();
}
```

---

## Packages and modules

The `use` keyword makes it possible to import another module, or one of its items, into the scope of a module:

```rust
// filename: src/my_module.rs

use crate::my_module::inner_module::inner_function;

pub fn my_function() {
    println!("Hello from my_module!");

    inner_function();
}
```

---

## Exercise

-   Move the definitions of the `Circle` and `Rectangle` structs into inner modules of the `shapes` module, and declare those modules inside the `shapes.rs` file.

-   Consume the structs defined inside the `shapes` module in the `main.rs` file, using the `use` keyword to import the inner modules.

---

## Vectors

A very common data structure in Rust is the **vector**. A vector is a collection of elements of the same type that can grow or shrink dynamically.

Vectors are similar to arrays but, unlike arrays, they can hold a variable number of elements, and their size can change while the program is running.

---

## Vectors

```rust
fn main() {
    let mut vec = Vec::new();

    vec.push(1);
    vec.push(2);
    vec.push(3);

    println!("{:?}", vec); // Prints "[1, 2, 3]"
}
```

---

## Vectors

A vector can be initialized with the static function `new`, with the static function `from`, or with the `vec!` macro:

```rust
fn main() {
    let mut v3: Vec<i32> = Vec::new();
    let v2 = Vec::from([1, 2, 3]);
    let v1 = vec![1, 2, 3];
}
```

---

## Vectors

An element of a vector is accessed through the `[]` operator:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    println!("{}", vec[0]); // Prints "1"
}
```

---

## Vectors

If an attempt is made to access an element that does not exist, the program will panic:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    println!("{}", vec[3]); // Panic: index out of bounds
}
```

---

## Exercise

-   Create a vector of integers and print the first element of the vector.

-   Try to access an element that does not exist and observe the behavior of the program.

---

## Vectors

To access an element of a vector safely, without causing the program to crash, the `get` method, which returns an `Option`, can be used:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    if let Some(x) = vec.get(3) {
        println!("{}", x);
    } else {
        println!("Element not found");
    }
}
```

---

## Vectors

An `Option` is an enum defined in the Rust standard library that represents a value that can be present or absent, and it is very important because **null values do not exist in Rust**.

An alternative to pattern matching is the `unwrap_or` method, which returns a default value if the element does not exist:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    let x_ref = vec.get(3).unwrap_or(&0); // x_ref: &i32
}
```

---

## Vectors

To avoid passing `unwrap_or` a default in the form of a reference to a constant value, the `copied` method can be used, which maps a value of type `Option<&T>` to a value of type `Option<T>` by copying the value of the reference:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    let x = vec.get(3).copied().unwrap_or(0);
}
```

---

## Vectors

To iterate over a vector, a `for` loop can be used:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    for item in &vec {
        println!("{}", item);
    }
}
```

In this case too, each element `item` will be of type `&i32`, and therefore a _reference_ to the original value.

---

## Vectors

Since a reference to the value contained in the vector is available during iteration, if the vector is mutable, the original value can be modified:

```rust
fn main() {
    let mut vec = vec![1, 2, 3];

    for item in &mut vec {
        *item += 1;
    }

    println!("{:?}", vec); // Prints "[2, 3, 4]"
}
```

---

## Vectors

If different data types need to be stored in the same vector, an enum can be used to define the different data types, and a vector of that type can then be created:

```rust
enum MyEnum {
    Int(i32),
    String(String),
}

fn main() {
    let mut vec: Vec<MyEnum> = Vec::new();

    vec.push(MyEnum::Int(1));
    vec.push(MyEnum::String(String::from("Hello")));
}
```

---

## Exercise

-   Create a vector of `Rectangle` and calculate the area of each rectangle using a `for` loop.

-   Print the sum of the areas of all the rectangles in the vector.

-   Create a vector of `Shape` that contains both `Circle` and `Rectangle`, and calculate the sum of the areas of all the shapes in the vector.

---

## Hash Maps

A **hash map** is a collection of key-value pairs, in which each key is unique and is used to access the corresponding value. Hash maps are similar to objects in JavaScript or dictionaries in Python.

```rust
use std::collections::HashMap;

fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    println!("{:?}", score);
}
```

---

## Hash Maps

To access the value associated with a key, the `get` method can be used:

```rust
fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    let name = String::from("Alice");
    let alice_score = score.get(&name); // alice_score: Option<&i32>
}
```

---

## Hash Maps

With hash maps too, as with vectors, the get method returns an `Option<&T>`, so pattern matching or the `unwrap_or` method can be used to handle absent values:

```rust
fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    let name = String::from("Charlie");
    let charlie_score = score.get(&name).copied().unwrap_or(0);
}
```

---

## Hash Maps

To iterate over a hash map, a `for` loop can be used:

```rust
fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    for (name, score) in &score {
        println!("{}: {}", name, score);
    }
}
```

The iterator returns a `(key, value)` tuple for each key-value pair in the hash map. In this case too, the elements are returned as references.

---

## Hash Maps

When the `insert` method is used, if the key is already present in the hash map, the value associated with the key will be overwritten:

```rust
fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    // Overwrites the value associated with the key "Alice"
    score.insert(String::from("Alice"), 30);

    println!("{:?}", score); // Prints "{"Alice": 30, "Bob": 20}"
}
```

---

## Hash Maps

To access a value already present in the hash map, or to create it if it does not exist, the `entry` method can be used:

```rust
fn main() {
    let mut score = HashMap::new();

    let alice_score = score.entry(String::from("Alice")).or_insert(0);
    *alice_score += 10;

    println!("{:?}", score); // Prints "{"Alice": 10}"
}
```

This pattern is very common when a value in a hash map needs to be updated.

---

## Open questions

The language now makes it possible to organize code and to manage collections of data. Still to be addressed:

- Handling errors from which a program can recover;
- Writing code that is valid for different types;
- Defining behaviors common to multiple types.
