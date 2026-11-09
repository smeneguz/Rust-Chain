---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 4

Errori, generics, trait e lifetime

---

## Gestione degli Errori

Normalmente, quando si verifica un errore a runtime, un programma scritto in Rust va in _panic_ e termina.

Sebbene a scatenare i _panic_ possano essere errori di programmazione, come ad esempio l'accesso a un indice non valido in un array, è possibile scatenare manualmente un _panic_ utilizzando la macro `panic!`:

```rust
fn main() {
    panic!("Something went wrong!");
}
```

---

## Gestione degli Errori

Dato che un _panic_ termina normalmente il programma e certi errori sono recuperabili, è spesso possibile gestire gli errori in modo più elegante.

Rust fornisce un meccanismo di gestione degli errori basato sull'enum `Result`, che rappresenta il risultato di un'operazione che può avere successo o meno.

`Result` è definito come segue:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

---

## Gestione degli Errori

L'operazione di apertura di un file `File::open`, ad esempio, restituisce un `Result` che può essere `Ok` se il file è stato aperto correttamente o `Err` se si è verificato un errore:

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

## Gestione degli Errori

Tipicamente le operazioni non avvengono all'interno della funzione `main`, ma all'interno di altre funzioni, dalle quali si desidera propagare l'errore verso la funzione chiamante.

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

## Gestione degli Errori

Rust mette a disposizione l'operatore `?`, che consente di propagare gli errori in modo più conciso:

```rust
use std::{fs::File, io::Read};

fn read_file_content(filename: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(filename)?;

    let mut content = String::new();
    file.read_to_string(&mut content)?;

    Ok(content)
}
```

Le funzioni che utilizzano l'operatore `?` devono restituire un `Result` o un `Option`, altrimenti il compilatore genererà un errore.

---

## Gestione degli Errori

Le operazioni che restituiscono un `Result` possono essere concatenate tra loro utilizzando l'operatore `?`:

```rust
fn read_file_content(filename: &str) -> Result<String, std::io::Error> {
    let mut content = String::new();
    File::open(filename)?.read_to_string(&mut content)?;

    Ok(content)
}
```

---

## Gestione degli Errori

L'operatore `?` può essere utilizzato solo in funzioni che restituiscono un `Result` o un `Option`.

Se si utilizza in una funzione che restituisce un tipo diverso, il compilatore genererà un errore e sarà quindi necessario gestire l'errore manualmente per esempio attraverso l'uso del pattern matching.

---

## Gestione degli Errori

L'utilizzo dell'operatore `?` con un `Option` è simile a quello con un `Result`, ma in questo caso non è necessario specificare il tipo di errore:

```rust
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
```

In questo caso, se il valore restituito da `next()` è `None`, la funzione restituirà `None` senza generare un errore; in caso contrario l'esecuzione continuerà normalmente.

---

## Generics

Così come in altri linguaggi, anche in Rust è possibile definire funzioni e strutture generiche, che possono operare su diversi tipi di dati.

Un generic è utile per rappresentare un comportamento che si può applicare a più tipi di dati, senza dover duplicare il codice per ogni tipo.

---

## Generics

La funzione `identity`, ad esempio, restituisce il valore passato come parametro. Dal momento che il tipo del parametro non è noto a priori, andrebbe implementata una versione della funzione per ogni possibile tipo:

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

Grazie ai generics, è possibile definire una sola funzione che accetta un parametro di tipo generico:

```rust
fn identity<T>(x: T) -> T {
    x
}
```

---

## Generics

I generics si possono usare anche con le structs:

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

Qualora un generic abbia bisogno di più tipi generici, questi possono essere separati con una virgola nella definizione del generic:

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

Come abbiamo già visto, i generics sono ampiamente usati anche negli enum:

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

Così come nelle funzioni, i generics si possono adottare anche nell'implementazione di metodi:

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

L'uso dei generics permette anche di imporre dei vincoli sull'implementazione di metodi, rendendoli disponibili solo per alcuni tipi di dato:

```rust
impl Point<f32> {
    fn distance(&self, other: &Point<f32>) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}
```

---

## Traits

I **traits** sono un modo per definire comportamenti comuni tra diversi tipi di dato. Un trait è simile a un'interfaccia in altri linguaggi di programmazione e consente di definire metodi che possono essere implementati da diversi tipi.

Un trait può essere definito utilizzando la parola chiave `trait`, seguita dal nome del trait e dai metodi che deve implementare:

```rust
trait Shape {
    fn area(&self) -> f64;
}
```

---

## Traits

Dopo aver definito un trait, è possibile implementarlo per un tipo specifico utilizzando la parola chiave `impl`:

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

Un trait può anche avere un'implementazione di default per i suoi metodi, che può essere sovrascritta dalle implementazioni specifiche:

```rust
trait Shape {
    fn area(&self) -> f64 {
        0.0
    }
}
```

---

## Traits

Un trait può essere usato come parametro di una funzione, consentendo di scrivere funzioni generiche che possono operare su diversi tipi di dato:

```rust
fn print_area(shape: &impl Shape) {
    println!("Area: {}", shape.area());
}
```

---

## Traits

L'uso di trait come parametri può essere anche espresso in forma estesa attraverso l'uso dei generics:

```rust
fn print_area<T: Shape>(item: &T) {
    println!("Area: {}", item.area());
}
```

Questa sintassi è nota come _trait bound_.

---

## Traits

L'uso della sintassi _trait bound_ può essere applicato anche a più trait, separando ciascun trait con un `+`:

```rust
fn print_area<T: Shape + Debug>(item: &T) {
    println!("Area: {}", item.area());
}
```

---

## Traits

In certe situazioni, per rendere il codice più leggibile, è anche possibile utilizzare il costrutto `where`:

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

Così come è possibile implementare un trait per un tipo specifico, è anche possibile specificare l'uso di un'implementazione vincolandola solamente a uno o più trait attraverso l'uso di generics.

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

I **lifetimes** sono un concetto fondamentale in Rust che consente di gestire la durata dei riferimenti e garantire la sicurezza della memoria.

Un lifetime è un periodo di tempo durante il quale un riferimento è valido e può essere utilizzato. Rust utilizza i lifetimes per garantire che i riferimenti non siano utilizzati dopo che il valore a cui puntano è stato deallocato.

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

In questo esempio la funzione `longest` restituisce un riferimento a una stringa, ma non è possibile determinare _a compile time_ se il riferimento restituito è a `s1` o a `s2`.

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

In una situazione come questa, non ci sarebbero problemi in quanto entrambi i riferimenti sarebbero validi fino alla fine della funzione `main`, ma il compilatore non può applicare questa regola in generale.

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

In questo caso, il compilatore non può garantire che `result` sia valido, in quanto `s2` non è più in scope quando il suo riferimento viene utilizzato attraverso `result`.

---

## Lifetimes

Per garantire che il riferimento restituito sia sempre valido, e impedire di utilizzare una funzione come `longest` in situazioni in cui il riferimento potrebbe andare fuori scope, è necessario specificare un lifetime. Il codice che viola questa regola non viene compilato.

Un lifetime indica a Rust qual è la durata di un riferimento e correla tra loro la durata di più riferimenti.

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

Scrivendo la funzione in questo modo, si specifica che il valore restituito resta valido finché lo sono entrambi i riferimenti passati come argomento. In questo modo il compilatore può garantire che il riferimento restituito sia sempre valido.

---

## Lifetimes

**Attenzione**: i lifetimes non hanno nessuna influenza sulla durata effettiva dei dati o il loro scope, ma sono semplicemente un'indicazione che il compilatore utilizza per garantire la sicurezza della memoria.

I lifetimes non sono un concetto di runtime, ma solo un concetto di compile time. Non influiscono sulle prestazioni del programma e non richiedono alcun overhead aggiuntivo.

---

## Lifetimes

Se vogliamo permettere ad una struct di contenere al suo interno dei riferimenti, dobbiamo specificare un lifetime per ogni riferimento contenuto nella struct:

```rust
struct Book<'a> {
    title: &'a str,
}
```

In questo modo garantiamo che la struct non possa esistere più a lungo del lifetime del riferimento contenuto al suo interno.

---

## Questioni aperte

Gli strumenti del linguaggio sono ora sufficienti per iniziare la costruzione del progetto. Restano da affrontare:

- I componenti che formano una blockchain;
- Le primitive crittografiche su cui si basano.
