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

## Introduzione

Lo scopo del percorso è quello di costruire una blockchain in Rust. Tale obiettivo sarà raggiunto attraverso lo studio di alcuni concetti fondamentali e la loro implementazione pratica.

---

## Sessione 1

Introduzione a Rust

---

## Cos'è Rust?

Rust è un linguaggio di programmazione di sistema progettato per essere veloce, sicuro e concorrente. È stato sviluppato per affrontare i problemi di sicurezza e prestazioni che si riscontrano nei linguaggi di programmazione tradizionali come C e C++.

---

## Caratteristiche principali di Rust

-   **Sicurezza della memoria**: Rust utilizza un sistema di gestione della memoria basato su _ownership_ e _borrowing_ per prevenire errori comuni come _null pointer dereferencing_ e _buffer overflows_.
-   **Ecosistema**: Rust ha un ecosistema in crescita, con una vasta gamma di librerie e strumenti disponibili attraverso il gestore di pacchetti _Cargo_.
-   **Tooling**: Rust offre strumenti avanzati per il debugging, il testing e la gestione delle dipendenze, rendendo lo sviluppo più efficiente e produttivo.
-   **Documentazione**: Rust ha una documentazione completa e ben strutturata, che rende più facile per i nuovi sviluppatori apprendere il linguaggio e le sue funzionalità.

---

## Hello, Rust!

```rust
fn main() {
    println!("Hello, Rust!");
}
```

Un programma Rust di base consiste in una funzione `main` che viene eseguita all'avvio del programma. La funzione `main` è obbligatoria in ogni programma Rust e rappresenta il punto di ingresso del programma.

---

## Installazione di Rust

Per installare Rust sul proprio sistema, è consigliato utilizzare `rustup`. Le istruzioni per l'installazione di `rustup` sono disponibili sul sito ufficiale di Rust, ma generalmente l'installazione avviene attraverso l'esecuzione del seguente comando:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Attenzione: è necessario avere un linker installato sul proprio sistema, come `gcc` o `clang`, per poter compilare i programmi Rust.

---

## Installazione di Rust

Dopo l'installazione di `rustup`, se già non è avvenuto, è necessario aggiornare il proprio ambiente (`.bashrc`, `.zshrc`, etc.) per includere il percorso di `rustup`, aggiungendo la seguente riga alla fine del file:

```bash
. "$HOME/.cargo/env"
```

Per rendere effettive le modifiche, è necessario eseguire il comando:

```bash
source ~/.bashrc # o source ~/.zshrc in base alla shell utilizzata
```

---

## Inizializzazione di un progetto Rust

Per inizializzare un nuovo progetto Rust si utilizza il comando `cargo new` seguito dal nome del progetto. Ad esempio, per creare un progetto chiamato `hello_rust`, si utilizza il comando:

```bash
cargo new hello_rust
```

Questo comando crea una nuova cartella chiamata `hello_rust` con la struttura di base di un progetto Rust, inclusi i file `Cargo.toml` e `src/main.rs`.

---

## Struttura di un progetto Rust

Ogni progetto Rust ha un file `Cargo.toml` che contiene le informazioni sul progetto, come il nome, la versione e le dipendenze.

La cartella `src` contiene il codice sorgente del progetto, con un file `main.rs` che contiene la funzione `main`, ed eventuali altri moduli.

---

## Compilazione ed esecuzione

Per compilare ed eseguire un progetto Rust, si utilizza il comando `cargo run` all'interno della cartella del progetto. Ad esempio, per eseguire il progetto `hello_rust`, si utilizza il comando:

```bash
cargo run
```

Questo comando compila il progetto e lo esegue, mostrando l'output nella console.

---

## Compilazione ed esecuzione

Per compilare l'eseguibile del progetto Rust senza eseguirlo, si utilizza il comando `cargo build`. Ad esempio, per compilare il progetto `hello_rust`, si utilizza il comando:

```bash
cargo build
```

È possibile compilare il progetto in modalità di debug o di rilascio. Per compilare in modalità di rilascio, si utilizza il comando:

```bash
cargo build --release
```

Questo comando genera un eseguibile ottimizzato per le prestazioni nella cartella `target/release`.

---

## Esercizio

-   Creare un nuovo progetto Rust chiamato `hello_rust`.
-   Modificare il file `src/main.rs` per stampare "Hello, Rust!".
-   Compilare ed eseguire il progetto utilizzando il comando `cargo run`.

---

## Variabili

In Rust, le variabili sono immutabili per default. Per dichiarare una variabile si utilizza la parola chiave `let`, seguita dal nome della variabile e dal valore assegnato. Ad esempio:

```rust
let x = 5;
```

Per dichiarare una variabile mutabile, si utilizza la parola chiave `mut`:

```rust
let mut x = 5;
x = 10;
```

---

## Tipi di dato

Rust supporta diversi tipi di dato primitivi, tra cui:

-   **Interi**: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `i128`, `u128`
-   **Floating point**: `f32`, `f64`
-   **Booleani**: `bool`
-   **Caratteri**: `char`
-   **Stringhe**: `&str` (stringa immutabile)
-   **Array**: `[T; N]`, dove `T` è il tipo degli elementi e `N` è la lunghezza dell'array
-   **Tuple**: `(T1, T2, ...)`, dove `T1`, `T2`, ... sono i tipi degli elementi della tupla

---

## Tipi di dato

Esistono anche dei tipi di dato più complessi che fanno parte della libreria standard di Rust, come:

-   **Vettori**: `Vec<T>`, una collezione dinamica di elementi dello stesso tipo
-   **HashMap**: `HashMap<K, V>`, una collezione di coppie chiave-valore
-   **Stringhe**: `String`, una collezione dinamica di caratteri
-   **Opzioni**: `Option<T>`, un tipo che può contenere un valore o essere `None`
-   **Risultati**: `Result<T, E>`, un tipo che rappresenta il risultato di un'operazione che può avere successo o fallire

---

## Esercizio

All'interno del proprio progetto `hello_rust`, modificare il file `src/main.rs` per dichiarare alcune variabili di diversi tipi di dato e stampare i loro valori:

-   Definire una variabile intera con segno su 32 bit `x` con valore `10`.
-   Definire una variabile mutabile intera senza segno su 8 bit `y` con valore `5`.
-   Modificare il valore di `y` a `20`.
-   Modificare il valore di `y` a `-20`. Cosa succede?
-   Definire una variabile booleana `is_active` con valore `true`.

Stampare i valori delle variabili utilizzando `println!`.

```rust
println!("x: {}", x);
```

---

## Funzioni

Rust, come molti altri linguaggi, supporta le funzioni. Le funzioni sono definite utilizzando la parola chiave `fn`, seguita dal nome della funzione, dai parametri e dal tipo di ritorno.

```rust
fn add(x: i32, y: i32) -> i32 {
    x + y
}
```

---

## Funzioni

La parola chiave `return` non è necessaria per restituire un valore, poiché l'ultima espressione di una funzione è automaticamente restituita fintanto che non termina con un punto e virgola.

```rust
fn add(x: i32, y: i32) -> i32 {
    // Consigliato: non usare return e punto e virgola
    x + y
}
```

```rust
fn add(x: i32, y: i32) -> i32 {
    // Non consigliato, ma valido: usare return e punto e virgola
    return x + y;
}
```

---

## Esercizio

Definire la funzione `add`, che accetta due parametri `u8` e restituisce un valore `u8`.

Invocare la funzione con i seguenti parametri:

-   `5` e `10`;
-   `5` e `-5`; Cosa succede?
-   `255` e `1`; Cosa succede?

---

## Scope delle variabili

In Rust, le variabili hanno uno _scope_ che determina la loro visibilità e durata. Lo _scope_ di una variabile è il blocco di codice in cui la variabile è valida e può essere utilizzata.

```rust
fn main() {
    let x = 5; // x è valido all'interno di main

    {
        let y = 10; // y è valido solo all'interno di questo blocco
        println!("x: {}, y: {}", x, y);
    }

    // y non è più valido qui
    // println!("y: {}", y); // Errore!
}
```

---

## Espressioni

In Rust, le espressioni sono costrutti che restituiscono un valore. Una riga di codice che non termina con un punto e virgola è considerata un'espressione e restituisce il risultato della sua operazione:

```rust
let x = {
    let y = 5;
    y + 1 // <-- Espressione
};
```

---

## Espressioni

In Rust si distinguono quindi le espressioni dalle dichiarazioni. Le dichiarazioni non restituiscono un valore e terminano con un punto e virgola:

```rust
let x = 5; // <-- Dichiarazione
```

Questa è una caratteristica importante e peculiare di Rust, che consente di scrivere codice più conciso e leggibile.

---

## Controllo del flusso

Rust supporta le strutture di controllo del flusso comuni, come `if`, `else`, `match`, `loop`, `while` e `for`.

---

## `if` e `else`

```rust
let x = 5;

if x < 10 {
    println!("x è minore di 10");
} else {
    println!("x è maggiore o uguale a 10");
}
```

`if` e `else` sono utilizzati per eseguire blocchi di codice condizionali. La condizione deve essere un'espressione booleana.

---

## Esercizio

Scrivere la funzione `check_number`, che accetta due parametri `i32` e restituisce una stringa che indica se il primo numero è maggiore, minore o uguale al secondo numero.

---

## `match`

```rust
let x = 5;

match x {
    1 => println!("x è 1"),
    2 => println!("x è 2"),
    3 => println!("x è 3"),
    _ => println!("x è un altro numero"),
}
```

`match` è un costrutto di controllo del flusso che consente di confrontare un valore con diversi modelli e di eseguire il blocco di codice associato al modello corrispondente. È simile a uno switch-case in altri linguaggi.

---

## `match`

Il _pattern matching_ è una caratteristica molto utilizzata in Rust, con la quale è possibile creare costrutti complessi in modo conciso e leggibile.

Sarà esplorata più nel dettaglio durante il resto del corso.

---

## `loop`

```rust
let mut i = 0;

let result = loop {
    if i >= 5 {
        break i;
    }

    println!("i è {}", i);

    i += 1;
};

println!("Il risultato è {result}");
```

---

## `loop`

`loop` è un costrutto di controllo del flusso che consente di eseguire un blocco di codice in modo ripetuto fino a quando non viene raggiunta una condizione di uscita.

Può essere interrotto utilizzando la parola chiave `break` e può restituire un valore, che può essere associato a una variabile.

---

## `while`

```rust
let mut i = 0;

while i < 5 {
    println!("i è {}", i);
    i += 1;
}
```

`while` è un costrutto di controllo del flusso che consente di eseguire un blocco di codice finché una condizione è vera. La condizione deve essere un'espressione booleana e il blocco di codice viene eseguito ripetutamente fino a quando la condizione diventa falsa.

---

## `for`

```rust
let numbers = [1, 2, 3, 4, 5];

for number in numbers {
    println!("Il numero è {}", number);
}
```

`for` è un costrutto di controllo del flusso che consente di iterare su una collezione, come un array o un vettore.

---

## Range di valori

È possibile definire un range di valori utilizzando l'operatore `..`:

```rust
let range = 1..5; // Include 1, 2, 3, 4, ma non 5
```

Utilizzando l'operatore `..=` è possibile includere anche il valore finale:

```rust
let range = 1..=5; // Include 1, 2, 3, 4, 5
```

Il valore restituito da questi operatori è rispettivamente un `Range` e un `RangeInclusive`, che possono essere utilizzato in un ciclo `for` o in altre operazioni.

---

## Esercizio

Scrivere una funzione `count` che riceve un parametro `u8` e stampa i numeri da `0` a quel numero.

Risolvere l'esercizio 3 volte, utilizzando prima un ciclo `while`, poi un ciclo `loop` e infine un ciclo `for`.

---

## Il tipo `String`

In Rust, il tipo `String` è una collezione dinamica di caratteri. È un tipo di dato che può essere modificato e ha una lunghezza variabile. A differenza del tipo `&str`, che è una stringa immutabile, `String` consente di modificare il contenuto della stringa.

```rust
let mut s = String::from("Hello");
s.push_str(", World!"); // Aggiunge una stringa alla fine
println!("{}", s); // Stampa "Hello, World!"
```

---

## Il tipo `String`

-   Il tipo `String` è allocato dinamicamente, il che significa che la memoria viene gestita automaticamente da Rust. Rappresenta una stringa _dinamica_ che può crescere e ridursi in base alle operazioni eseguite su di essa;
-   Il tipo `&str` è un riferimento a una sequenza di caratteri immutabile. È spesso utilizzato per riferirsi a stringhe letterali o a porzioni di stringhe (slice).

---

## Il tipo `String`

È possibile creare una `String` a partire da una stringa `&str` utilizzando la funzione `String::from`:

```rust
let s = String::from("Hello, Rust!");
```

È anche possibile trasformare una `String` in un `&str` attraverso la coercion:

```rust
let s = String::from("Hello, Rust!");
let s_ref: &str = &s; // Coercion da String a &str
```

---

## Esercizio

Scrivere la funzione `greet`, che accetta un parametro `String` e stampa un messaggio di saluto `Hello, <nome>!`, dove `<nome>` è il valore della stringa passata come parametro.

---

## Questioni aperte

I programmi scritti finora utilizzano valori semplici e funzioni. Restano da affrontare:

- Il modo in cui Rust gestisce la memoria senza un garbage collector;
- La definizione di tipi di dato propri.
