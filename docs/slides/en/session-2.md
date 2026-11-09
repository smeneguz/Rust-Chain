---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 2

Ownership and data structures

---

## Ownership and Borrowing

**Ownership** is a fundamental concept in Rust that determines how memory is managed and how data is transferred between variables.

In Rust, each value is owned by a single variable at a time. When a value is transferred to another variable, ownership is transferred and the original variable can no longer be used. When the value goes out of _scope_, the memory is automatically freed.

---

## Ownership and Borrowing

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = s1; // s1 can no longer be used

    println!("{}", s1); // Error: s1 is no longer valid
}
```

In this example, ownership of the memory of the string "Hello" is initially assigned to `s1`. When `s1` is assigned to `s2`, ownership is transferred and `s1` can no longer be used.

---

## Ownership and Borrowing

**Borrowing** makes it possible to access a value without transferring its ownership. In Rust, a value can be borrowed immutably or mutably.

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = &s1; // s2 borrows s1

    println!("{}", s1); // s1 is still valid
    println!("{}", s2); // s2 is valid
}
```

In this example, `s2` borrows `s1` without transferring its ownership. Both variables can be used without problems.

---

## Ownership and Borrowing

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &mut s1; // s2 borrows s1 mutably

    s2.push_str(", World!"); // Modifies s1 through s2

    println!("{}", s1);
}
```

In this example, `s2` borrows `s1` mutably. Only one variable can hold a mutable borrow at a time, which means that immutable and mutable borrows cannot exist at the same time.

---

## Ownership and Borrowing

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &mut s1;
    let s3 = &mut s1;
    // Error: multiple mutable borrows cannot exist at the same time

    println!("{s2}");
}
```

In this example, an error occurs because `s2` and `s3` attempt to borrow `s1` mutably at the same time. Rust prevents this situation to guarantee memory safety.

---

## Ownership and Borrowing

Rust also prevents mutable and immutable borrows from being active at the same time:

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &s1; // Immutable borrow
    let s3 = &mut s1; // Error!

    println!("{s2}");
}
```

In this example, `s2` borrows `s1` immutably, while `s3` attempts to borrow `s1` mutably. Rust prevents this situation to guarantee memory safety.

---

## Ownership and Borrowing

When an instance of a variable is created, it is valid only within the _scope_ in which it was created. When the instance goes out of _scope_, the memory is automatically freed.

---

## Ownership and Borrowing

However, the instance can be moved to another _scope_ by passing its _ownership_:

```rust
fn create_string() -> String {
    let s = String::from("Hello");

    // Ownership of s is returned
    s
}

fn main() {
    // Ownership of s is transferred to s1
    let s1 = create_string();

    // s1 is valid
    println!("{}", s1);
}
```

---

## Exercise

Fix the following code so that it compiles correctly:

```rust
fn print_message(msg: String) {
    println!("{}", msg);
}

fn main() {
    let message = String::from("Hello, Rust!");
    print_message(message);
    println!("{}", message);
}
```

---

## Slices

A **slice** is a reference to a portion of an array or a string. Slices are useful for accessing part of an array or a string without copying the data.

```rust
fn main() {
    let s = String::from("Hello, World!");

    // Immutable borrow of the first 5 characters of the string
    let slice = &s[0..5];

    println!("{}", slice); // Prints "Hello"
}
```

---

## Slices

A slice can also be created for arrays:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Immutable borrow of the first 3 elements of the array
    let slice = &arr[0..3];

    // Prints "[1, 2, 3]"
    println!("{:?}", slice);

    // :? is a debug format
}
```

---

## Slices

When a slice is defined, the second index can be omitted:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Immutable borrow of the last 3 elements of the array
    let slice = &arr[2..];

    // Prints "[3, 4, 5]"
    println!("{:?}", slice);
}
```

In this case, the slice contains all the elements of the array from index 2 to the end of the array.

---

## Slices

To create a slice that contains all the elements of the array, both indices can be omitted:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Immutable borrow of all the elements of the array
    let slice = &arr[..];

    // Prints "[1, 2, 3, 4, 5]"
    println!("{:?}", slice);
}
```

---

## Slices

Using a slice that contains the entire array is useful because the type of the slice does not have a length known at compile time and is therefore more versatile when it must be passed as a parameter to a function.

Although Rust is typically able to coerce the type of a reference to an array into a slice, it is good practice to use slices to avoid confusion.

---

## Slices

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Immutable borrow of all the elements of the array
    let slice = &arr[..];

    // Passes the slice to the function
    print_slice(slice);
}

fn print_slice(slice: &[i32]) {
    for &item in slice {
        println!("{}", item);
    }
}
```

---

## Exercise

Write the `sum_even` function, which accepts a slice of `i32` and returns the sum of all the even numbers in the slice.

```rust
let result = sum_even(&[1, 2, 3, 4, 5, 6]);
println!("The sum of the even numbers is: {}", result); // 12
```

---

## Structs

**Structs** are a way to define data structures in Rust. Each struct can contain several fields, each with a specific type. Structs are similar to classes in other programming languages, but they do not support inheritance.

---

## Structs

```rust
struct Person {
    name: String,
    age: u32,
}

fn main() {
    let person = Person {
        name: String::from("Alice"),
        age: 30,
    };

    println!("Name: {}, Age: {}", person.name, person.age);
}
```

---

## Structs

When an _instance_ of a struct is created, if the instance is immutable then all the fields of the struct are immutable as well. To modify a field of a struct, the instance must be declared as mutable:

```rust
// ...
fn main() {
    let mut person = Person {
        name: String::from("Alice"),
        age: 30,
    };

    person.age += 1; // Modifies the age field

    println!("Name: {}, Age: {}", person.name, person.age);
}
```

---

## Structs

An instance of a struct can be moved into another variable, transferring ownership of the fields:

```rust
fn create_person(name: &str, age: u32) -> Person {
    let person = Person {
        name: String::from(name),
        age: age,
    };

    // Ownership of person is returned
    person
}
```

---

## Structs

When a struct is created, its fields can be initialized with a variable that has the same name as the field:

```rust
fn create_person(name: String, age: u32) -> Person {
    Person {
        name,
        age,
    }
}
```

---

## Structs

To create a new struct from another one, the _struct update syntax_ can be used:

```rust
fn main() {
    let person1 = create_person(String::from("Alice"), 30);

    // Creates a new struct from person1
    let person2 = Person {
        name: String::from("Bob"),
        ..person1
    };

    println!("Name: {}, Age: {}", person2.name, person2.age);
}
```

---

## Structs

**Warning**: when the _struct update syntax_ is used, the non-primitive fields of the original struct are _moved_ to the new struct. These fields will therefore no longer be available in the original struct.

---

## Exercise

-   Create a struct `Rectangle` that represents a rectangle with the fields `width` and `height` of type `f64`.

-   Create a function `create_rectangle` that accepts the parameters `width` and `height` and returns an instance of `Rectangle`.

-   Create a function `area` that accepts an instance of `Rectangle` and returns the area of the rectangle.

---

## Structs

Structs can also be created with unnamed fields, thereby emulating a tuple while giving a name to the structure that it defines:

```rust
struct Point(i32, i32);

fn main() {
    let point = Point(10, 20);

    println!("x: {}, y: {}", point.0, point.1);
}
```

These structs are called _tuple structs_ and are useful for defining a type that represents a tuple with a specific meaning.

---

## Structs

A struct created without fields is called a _unit struct_:

```rust
struct Unit;

fn main() {
    let unit = Unit;

    println!("Unit struct created!");
}
```

These structs are useful for defining a type with no associated data, for example to implement a trait or as a placeholder in a collection.

---

## Exercise

-   Create a tuple struct `Point` that represents a point in two-dimensional space with two fields of type `f64`, and a function `create_point` that accepts the parameters `x` and `y` and returns an instance of `Point`.

-   Create a function `distance` that accepts two instances of `Point` and returns the distance between the two points using the Euclidean distance formula.

-   Create a struct `Circle` that represents a circle with a `center` field of type `Point` and a `radius` field of type `f64`.

-   Create a function `create_circle` that accepts an instance of `Point` and a `radius` and returns an instance of `Circle`.

---

## Structs

Methods, which are functions associated with a struct, can be implemented on a struct. Methods are defined inside an `impl` block and can access the fields of the struct.

```rust
// ...
impl Person {
    fn new(name: String, age: u32) -> Person {
        Person { name, age }
    }

    fn greet(&self) {
        println!("Hello, I am {} and I am {} years old", self.name, self.age);
    }
}
```

---

## Structs

When a method defined inside an `impl` block receives a reference to `self`, or `self` itself, as a parameter, it is considered an instance method.

In this case, the method can access the fields of the struct and modify them if `self` is mutable.

```rust
impl Person {
    fn set_age(&mut self, age: u32) {
        self.age = age;
    }
}
```

---

## Structs

When a method defined inside an `impl` block does not receive a reference to `self`, or `self` itself, as a parameter, it is considered a static method.

Such methods are invoked directly on the struct and not on an instance of it. They can be used to create new objects or to perform static operations.

```rust
impl Person {
    fn new(name: String, age: u32) -> Person {
        Person { name, age }
    }
}
```

---

## Structs

Instance methods are invoked with the `.` symbol, while static methods are invoked directly on the struct with the `::` symbol:

```rust
fn main() {
    let mut person = Person::new(String::from("Alice"), 30);

    person.greet(); // Invokes the greet method
    person.set_age(31); // Invokes the set_age method
}
```

---

## Exercise

-   Modify the `Rectangle` struct so that it includes the `create_rectangle` and `area` functions as methods of the struct.

-   Modify the `Point` struct so that it includes the `create_point` and `distance` functions as methods of the struct.

-   Modify the `Circle` struct so that it includes the `create_circle` function as a method of the struct.

> Note: the `create_rectangle`, `create_point`, and `create_circle` functions can be named `new`, in order to follow the Rust convention for methods that create new instances.

---

## Open questions

Memory management and structs make it possible to model composite data. The following topics remain to be addressed:

- The representation of a value that can take different forms;
- The organization of code into modules;
- Variable-size collections.
