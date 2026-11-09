---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 3

Enum, moduli e collezioni

---

## Enums

Gli **enums** (enumerazioni) sono un modo per definire un tipo che può assumere uno dei diversi valori possibili. Gli enums sono utili quando si desidera rappresentare un insieme limitato di valori.

Possono essere utilizzati per rappresentare stati, eventi o qualsiasi altro tipo di dato che può avere un numero finito di varianti.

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

Spesso è necessario associare dei dati contestualmente all'uso di un enum. Per esempio potremmo voler associare una velocità alla direzione. Un approccio possibile è quello di usare una struct:

```rust
struct Movement {
    direction: Direction,
    speed: u32,
}
```

---

## Enums

Tuttavia Rust permette di associare dei dati direttamente a un enum:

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

Associare dati ad un enum permette di scrivere codice più conciso e leggibile, evitando la necessità di creare strutture dati separate per ogni variante dell'enumerazione.

Inoltre, ogni variante di un enum può avere un valore associato di tipo diverso, il che consente di rappresentare una vasta gamma di dati in modo flessibile e potente.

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

Quando si lavora con gli Enums, è comune utilizzare il pattern matching per gestire le diverse varianti.

Il pattern matching consente di confrontare un valore con diversi modelli e di eseguire il blocco di codice associato al modello corrispondente.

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

Se l'enum ha varianti con dati associati, è possibile accedere a tali dati all'interno del blocco `match`:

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

Quando si usa un blocco `match` è necessario gestire tutte le varianti dell'enum. Se non si gestiscono tutte le varianti, il compilatore genererà un errore.

Tuttavia è possibile aggiungere una condizione di default che riceverà tutte le varianti non gestite:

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

## Esercizio

-   Creare un enum `Shape` che rappresenta le forme geometriche `Circle` e `Rectangle`, con i campi appropriati per ciascuna forma.

-   Creare un'istanza di `Shape` per una forma a scelta e utilizzare il pattern matching per calcolare e stampare a schermo l'area di tale forma.

---

## Pattern Matching

Un'alternativa al blocco `match` è l'uso di un blocco `if let`, che consente di gestire solo una variante specifica dell'enum:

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

## Esercizio

Modificare l'esercizio precedente per utilizzare un blocco `if let` al posto del blocco `match` per calcolare e stampare l'area della forma geometrica.

---

## Pacchetti e moduli

Ogni progetto Rust può importare pacchetti esterni e definire moduli interni per organizzare il codice.

I pacchetti esterni possono essere installati tramite il gestore di pacchetti _Cargo_ e possono essere utilizzati per estendere le funzionalità del progetto.

---

## Pacchetti e moduli

Per aggiungere un pacchetto esterno al progetto, è necessario modificare il file `Cargo.toml` e aggiungere la dipendenza desiderata, oppure utilizzare il comando `cargo add`:

```bash
cargo add rand@0.8
```

---

## Pacchetti e moduli

Una volta aggiunta la dipendenza, è possibile importarla nel codice sorgente utilizzando la parola chiave `use`:

```rust
use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();
    let n: u32 = rng.gen_range(1..10);
    println!("Random number: {}", n);
}
```

---

## Pacchetti e moduli

È anche possibile utilizzare le funzioni e le strutture definite da un pacchetto esterno senza importarle esplicitamente:

```rust
fn main() {
    let n: u8 = rand::random();
    println!("Random number: {}", n);
}
```

---

## Esercizio

-   Installare il pacchetto `rand` e utilizzarlo per creare una funzione che riceva due numeri interi senza segno e restituisca un numero casuale compreso tra i due numeri.

-   Installare il pacchetto `chrono` e utilizzarlo per stampare la data e l'ora correnti.

---

## Pacchetti e moduli

Per definire un modulo _interno_ al progetto si utilizza la parola chiave `mod`, seguita dal nome del modulo. I moduli possono essere definiti all'interno dello stesso file in cui si trova la funzione `main`, oppure in file separati aventi lo stesso nome del modulo.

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

## Pacchetti e moduli

Quando si definisce il contenuto di un modulo, la visibilità di default di tale contenuto è `private`. Per rendere tale contenuto visibile all'esterno del modulo, è necessario dichiararlo come `pub`.

Questo vale anche per i _campi_ di una struct, che per default sono `private`:

```rust
pub struct MyStruct {
    pub field1: String,
    field2: String, // private
}
```

---

## Pacchetti e moduli

Per definire un modulo in un file separato, è necessario creare un nuovo file con lo stesso nome del modulo all'interno della cartella `src`.

Ad esempio, per definire un modulo chiamato `my_module`, è necessario creare un file chiamato `my_module.rs` all'interno della cartella `src`.

```rust
// filename: src/my_module.rs
pub fn my_function() {
    println!("Hello from my_module!");
}
```

---

## Pacchetti e moduli

All'interno del file `main.rs` è possibile dichiarare il modulo utilizzando la parola chiave `mod`:

```rust
// filename: src/main.rs

mod my_module;

fn main() {
    my_module::my_function();
}
```

---

## Esercizio

-   Creare un modulo chiamato `shapes` che contenga le definizioni delle struct `Circle` e `Rectangle`, con i metodi per calcolare l'area di ciascuna forma.

-   All'interno del file `main.rs`, dichiarare il modulo `shapes` e utilizzare le struct definite al suo interno per calcolare e stampare l'area di un cerchio e di un rettangolo.

---

## Pacchetti e moduli

Un modulo può anche essere definito all'interno di un altro modulo. In questo caso, se si vuole che il modulo interno sia visibile all'esterno, è necessario dichiararlo come `pub`:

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

## Pacchetti e moduli

Quando si vuole definire un modulo interno in un file separato, è necessario creare una cartella con lo stesso nome del modulo esterno e all'interno di essa creare un file chiamato come il modulo interno:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");
}
```

---

## Pacchetti e moduli

Il modulo interno andrà quindi _dichiarato_ all'interno del modulo esterno:

```rust
// filename: src/my_module.rs

pub mod inner_module; // dichiara il modulo interno

pub fn my_function() {
    println!("Hello from my_module!");
}
```

---

## Pacchetti e moduli

Per riferirsi ad un contenuto di un modulo interno si può utilizzare il suo percorso completo:

```rust
// filename: src/main.rs

mod my_module;

fn main() {
    my_module::my_function();
    my_module::inner_module::inner_function();
}
```

---

## Pacchetti e moduli

Da un modulo interno è possibile accedere a un modulo esterno utilizzando la parola chiave `super`:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");

    super::my_function();
}
```

---

## Pacchetti e moduli

Ci si può anche riferire a un modulo esterno utilizzando il suo percorso assoluto, partendo dalla radice del progetto attraverso la parola chiave `crate`:

```rust
// filename: src/my_module/inner_module.rs

pub fn inner_function() {
    println!("Hello from inner_module!");

    crate::my_module::my_function();
}
```

---

## Pacchetti e moduli

La parola chiave `use` permette di importare all'interno dello scope di un modulo un altro modulo o un suo contenuto:

```rust
// filename: src/my_module.rs

use crate::my_module::inner_module::inner_function;

pub fn my_function() {
    println!("Hello from my_module!");

    inner_function();
}
```

---

## Esercizio

-   Spostare le definizioni delle struct `Circle` e `Rectangle` in moduli interni al modulo `shapes`, e dichiarare tali moduli all'interno del file `shapes.rs`.

-   Consumare le struct definite all'interno del modulo `shapes` nel file `main.rs`, utilizzando la parola chiave `use` per importare i moduli interni.

---

## Vectors

Una struttura dati molto comune in Rust è il **vettore**. Un vettore è una collezione di elementi dello stesso tipo, che può crescere o ridursi dinamicamente.

I vettori sono simili agli array, ma a differenza degli array, i vettori possono contenere un numero variabile di elementi e la loro dimensione può cambiare durante l'esecuzione del programma.

---

## Vectors

```rust
fn main() {
    let mut vec = Vec::new();

    vec.push(1);
    vec.push(2);
    vec.push(3);

    println!("{:?}", vec); // Stampa "[1, 2, 3]"
}
```

---

## Vectors

Un vettore si può inizializzare con la funzione statica `new`, con la funzione statica `from` oppure con la macro `vec!`:

```rust
fn main() {
    let mut v3: Vec<i32> = Vec::new();
    let v2 = Vec::from([1, 2, 3]);
    let v1 = vec![1, 2, 3];
}
```

---

## Vectors

L'accesso ad un elemento di un vettore avviene tramite l'operatore `[]`:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    println!("{}", vec[0]); // Stampa "1"
}
```

---

## Vectors

Se si prova ad accedere a un elemento che non esiste, il programma andrà in panico:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    println!("{}", vec[3]); // Panico: indice fuori dai limiti
}
```

---

## Esercizio

-   Creare un vettore di interi e stampare il primo elemento del vettore.

-   Provare ad accedere a un elemento che non esiste e osservare il comportamento del programma.

---

## Vectors

Per effettuare l'accesso sicuro ad un elemento di un vettore, evitando che il programma vada in crash, è possibile utilizzare il metodo `get`, che restituisce una `Option`:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    if let Some(x) = vec.get(3) {
        println!("{}", x);
    } else {
        println!("Elemento non trovato");
    }
}
```

---

## Vectors

Una `Option` è un enum definito nella libreria standard di Rust che rappresenta un valore che può essere presente o assente, ed è molto importante in quanto **in Rust non esistono i valori nulli**.

Un'alternativa al pattern matching è l'uso del metodo `unwrap_or` che restituisce un valore di default se l'elemento non esiste:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    let x_ref = vec.get(3).unwrap_or(&0); // x_ref: &i32
}
```

---

## Vectors

Per evitare di passare un default come reference ad un valore costante ad `unwrap_or`, è possibile utilizzare il metodo `copied`, che mappa un valore di tipo `Option<&T>` in un valore di tipo `Option<T>` copiando il valore del riferimento:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    let x = vec.get(3).copied().unwrap_or(0);
}
```

---

## Vectors

Per iterare su un vettore si può utilizzare un ciclo `for`:

```rust
fn main() {
    let vec = vec![1, 2, 3];

    for item in &vec {
        println!("{}", item);
    }
}
```

Anche in questo caso ogni elemento `item` sarà di tipo `&i32` e quindi un _riferimento_ al valore originale.

---

## Vectors

Avendo a disposizione un riferimento al valore contenuto nel vettore durante l'iterazione, se il vettore è mutabile, è possibile modificare il valore originale:

```rust
fn main() {
    let mut vec = vec![1, 2, 3];

    for item in &mut vec {
        *item += 1;
    }

    println!("{:?}", vec); // Stampa "[2, 3, 4]"
}
```

---

## Vectors

Se dovesse essere necessario salvare tipi di dato differenti all'interno dello stesso vettore, è possibile utilizzare un enum per definire i diversi tipi di dato e poi creare un vettore di quel tipo:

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

## Esercizio

-   Creare un vettore di `Rectangle` e calcolare l'area di ciascun rettangolo utilizzando un ciclo `for`.

-   Stampare la somma delle aree di tutti i rettangoli presenti nel vettore.

-   Creare un vettore di `Shape` che contenga sia `Circle` che `Rectangle`, e calcolare la somma delle aree di tutte le forme presenti nel vettore.

---

## Hash Maps

Una **hash map** è una collezione di coppie chiave-valore, in cui ogni chiave è unica e viene utilizzata per accedere al valore corrispondente. Le hash map sono simili agli oggetti in JavaScript o ai dizionari in Python.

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

Per accedere al valore associato a una chiave, si può utilizzare il metodo `get`:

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

Anche nel caso delle hash map, come per i vettori, il metodo get restituisce un `Option<&T>`, quindi è possibile utilizzare il pattern matching o il metodo `unwrap_or` per gestire i valori assenti:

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

Per iterare su una hash map si può utilizzare un ciclo `for`:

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

L'iteratore restituisce una tupla `(key, value)` per ogni coppia chiave-valore presente nella hash map. Anche in questo caso, gli elementi sono restituiti come riferimenti.

---

## Hash Maps

Quando si utilizza il metodo `insert`, se la chiave è già presente nella hash map, il valore associato alla chiave verrà sovrascritto:

```rust
fn main() {
    let mut score = HashMap::new();

    score.insert(String::from("Alice"), 10);
    score.insert(String::from("Bob"), 20);

    // Sovrascrive il valore associato alla chiave "Alice"
    score.insert(String::from("Alice"), 30);

    println!("{:?}", score); // Stampa "{"Alice": 30, "Bob": 20}"
}
```

---

## Hash Maps

Per accedere ad un valore già presente nella hash map, oppure crearlo se non esiste, si può utilizzare il metodo `entry`:

```rust
fn main() {
    let mut score = HashMap::new();

    let alice_score = score.entry(String::from("Alice")).or_insert(0);
    *alice_score += 10;

    println!("{:?}", score); // Stampa "{"Alice": 10}"
}
```

Questo pattern è molto comune quando si vuole aggiornare un valore in una hash map.

---

## Questioni aperte

Il linguaggio permette ora di organizzare il codice e di gestire collezioni di dati. Restano da affrontare:

- La gestione degli errori da cui un programma può riprendersi;
- La scrittura di codice valido per tipi diversi;
- La definizione di comportamenti comuni a più tipi.
