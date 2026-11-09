---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 7

Parallelization and Asynchronous Programming in Rust

---

## Parallelization

Rust, as a systems programming language, provides native support for concurrent and parallel programming. Concurrency management in Rust is based on concepts such as "threads," "message passing," and "shared state."

---

## Parallelization

The term `thread` in Rust refers to an independent unit of execution that can run in parallel with other threads.

Rust provides the standard module `std::thread` to create and manage threads.

---

## Parallelization

The concept of "message passing" in Rust refers to communication between threads by sending messages.

Rust provides the `std::sync::mpsc` module (multiple producer, single consumer) to create communication channels between threads.

---

## Parallelization

"Shared state" in Rust refers to sharing data between threads. Rust provides the `std::sync` module, which includes synchronization primitives such as `Mutex` and `RwLock` to protect concurrent access to shared data, and `Arc` (Atomic Reference Counting) for safe data sharing between threads.

---

## Parallelization

```rust

use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("Child thread: {}", i);
        }
    });

    for i in 1..5 {
        println!("Main thread: {}", i);
    }

    handle.join().unwrap();
}

```

---

## Parallelization

When a thread is created in Rust using `thread::spawn`, a `JoinHandle` is returned, which represents the newly created thread.

After starting a thread, the main thread can continue performing other operations. To wait for the child thread to finish its execution, the `join` method is used on the `JoinHandle`.

**The order of execution between the main thread and the child thread is not guaranteed, since both threads run in parallel.**

---

## Parallelization

Since in Rust the _ownership_ of a value belongs to the _scope_ in which it was created, when a child thread is created, decisions must be made about how data is shared between the main thread and the child thread.

-   A piece of data can be moved into the child thread, transferring its ownership to the child thread itself and making it no longer accessible from the main thread;
-   A piece of data can be shared _read-only_ using a smart pointer such as `Arc`, which allows multiple threads to hold a shared reference to immutable data;
-   A piece of data can be shared _for reading and writing_ between threads using `Arc<Mutex<T>>`, which allows multiple threads to hold a shared reference to mutable data, protecting concurrent access through a mutex.

---

## Parallelization

To _move_ data from the main thread to the child thread, the `move` keyword is used in the closure passed to `thread::spawn`.

```rust
let data = vec![1, 2, 3];

let handle = thread::spawn(move || {
    println!("Data in the child thread: {:?}", data);
});

// `data` is no longer accessible from the main thread

handle.join().unwrap();
```

---

## Parallelization

To _share_ data _read-only_ between threads, `Arc` is used.

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);

let data_clone = Arc::clone(&data);

let handle = thread::spawn(move || {
    println!("Data in the child thread: {:?}", data_clone);
});

println!("Data in the main thread: {:?}", data);

handle.join().unwrap();
```

---

## Parallelization

To _share_ data _for reading and writing_ between threads, `Arc<Mutex<T>>` is used.

```rust
use std::sync::{Arc, Mutex};
let data = Arc::new(Mutex::new(0));
let data_clone = Arc::clone(&data);

let handle = thread::spawn(move || {
    let mut num = data_clone.lock().unwrap();
    *num += 1;
});

{
    let mut num = data.lock().unwrap();
    *num += 1;
}

handle.join().unwrap();
println!("Final value: {}", *data.lock().unwrap());
```

---

## Parallelization

For data to be shared between threads in Rust, the type of the data must implement the `Send` and `Sync` traits.

-   A type implements the `Send` trait if it can be safely transferred between threads. Most primitive types and standard data structures in Rust implement `Send` automatically.

-   A type implements the `Sync` trait if it can be safely shared between threads. In other words, a type is `Sync` if an immutable reference to that type can be shared among multiple threads without causing race conditions.

---

## Async Rust

Rust also provides an asynchronous programming model based on "futures" (promises of values that will be available in the future) and "async/await" to make it easier to write asynchronous code in a way similar to synchronous code.

---

## Async Rust

Although Rust defines support for asynchronous programming in the language itself, the actual implementation of asynchronous functionality is handled by external libraries called "runtimes." The most popular runtime, considered the de facto standard for asynchronous programming in Rust, is ["Tokio"](https://tokio.rs/).

```

cargo add tokio --features full

```

---

## Async Rust

The basic principle of asynchronous programming is that time-consuming operations (I/O, network, etc.) do not block the execution of the program, which can continue performing other operations while it waits for those operations to complete.

When the asynchronous operation is complete, the runtime notifies the program and allows the code that depends on the result of the operation to resume execution.

---

## Async Rust

The implementation of an asynchronous runtime involves the use of an "event loop," which manages asynchronous operations and coordinates the execution of "futures."

The event loop monitors the state of asynchronous operations and wakes the "futures" when their results are available.

---

## Async Rust

The main construct is therefore the `Future`, which represents an asynchronous operation that will produce a value in the future. "Futures" are similar to "Promises" in JavaScript.

When an asynchronous function is defined in Rust, it automatically returns a "future."

```rust
async fn fetch_data() -> Result<String, Error> {}
```

Equivalent to:

```rust
fn fetch_data() -> impl Future<Output = Result<String, Error>> {}
```

---

## Async Rust

Inside an `async` function, the `await` keyword can be used to suspend the execution of the function until the "future" is complete.

```rust
async fn process_data() -> Result<(), Box<dyn Error>> {
    let data = fetch_data().await?;
    println!("Data received: {}", data);
    Ok(())
}
```

Note that `await` is a keyword that is _chained_ to the expression producing the "future" to be awaited, and if the result contained in the "future" is a `Result`, the `?` operator can be used to propagate any errors.

---

## Async Rust

To run asynchronous code, an asynchronous runtime must be started. With Tokio, the `#[tokio::main]` macro can be used to automatically create a runtime and start the `main` function as an asynchronous function.

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    process_data().await?;
    Ok(())
}
```

---

## Async Rust

The difference between asynchronous code and thread-based code is that asynchronous code does not create new threads for each operation, but uses a single thread (or a limited number of threads) to handle many asynchronous operations efficiently.

Both models have their advantages and disadvantages, and the choice between the two depends on the specific needs of the application.

---

## Async Rust

-   The thread-based model is more effective for CPU-bound operations, since each thread can run in parallel on separate CPU cores.

-   The asynchronous model is more effective for I/O-bound operations, since it makes it possible to handle many waiting operations without blocking the execution of the program, and also for a large number of simultaneous connections, as in web servers (creating a thread has a significant overhead in terms of memory and creation time).

The two models can be combined in an application to exploit the advantages of both.

---

## Async Rust

With Tokio, in addition to creating asynchronous functions, it is possible to create asynchronous tasks using `tokio::spawn`, which allows a "future" to be executed concurrently.

```rust
tokio::spawn(async move {
    42
});
```

---

## Async Rust

When a task is created, the `JoinHandle` returned by `tokio::spawn` can be awaited to obtain the result of the asynchronous operation executed in the task.

```rust
let handle = tokio::spawn(async move {
    42
});

let result = handle.await?;
```

The result of `handle.await` is a `Result` that indicates whether the task terminated correctly, with its return value, or whether an error of type `tokio::task::JoinError` occurred.

---

## Async Rust

The difference in syntax between `std::thread::spawn` and `tokio::spawn` is subtle but important: the former accepts a normal closure, while the latter accepts a _future_ (defined with `async move`).

```rust
// std::thread::spawn
let handle = std::thread::spawn(|| {
    // synchronous code
});

// tokio::spawn
let handle = tokio::spawn(async move {
    // asynchronous code
});
```

---

## Async Rust

-   A _closure_ is an anonymous function that implements one or more of the `Fn`, `FnMut`, or `FnOnce` traits.

-   A _future_ is an object that represents an asynchronous operation that will produce a value in the future and implements the `Future` trait, on which the `await` keyword can be used to wait for the asynchronous operation to complete.

---

## Async Rust

The main difference between `std::thread::spawn` and `tokio::spawn` is that the former creates a new system thread, while the latter creates an asynchronous "task" managed by the Tokio runtime.

This means that blocking operations must be avoided inside a "task" created with `tokio::spawn`, since they could block the entire asynchronous runtime, or at least one of the threads in the runtime's thread pool.

---

## Open questions

Threads and asynchronous programming make it possible to carry out several activities at the same time. The following remain to be addressed:

- Agreement among the nodes on a single chain;
- Running block production in a dedicated thread.
