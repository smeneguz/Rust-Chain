---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 7

Parallelizzazione e Programmazione Asincrona in Rust

---

## Parallelizzazione

Rust, come linguaggio di programmazione di sistema, fornisce un supporto nativo per la programmazione concorrente e parallela. La gestione della concorrenza in Rust si basa su concetti come "thread", "message passing" e "shared state".

---

## Parallelizzazione

Quando si parla di `thread` in Rust, ci si riferisce a un'unità di esecuzione indipendente che può essere eseguita in parallelo con altri thread.

Rust fornisce il modulo standard `std::thread` per creare e gestire i thread.

---

## Parallelizzazione

Il concetto di "message passing" in Rust si riferisce alla comunicazione tra thread tramite l'invio di messaggi.

Rust fornisce il modulo `std::sync::mpsc` (multiple producer, single consumer) per creare canali di comunicazione tra thread.

---

## Parallelizzazione

Lo "shared state" in Rust si riferisce alla condivisione di dati tra thread. Rust fornisce il modulo `std::sync` che include primitive di sincronizzazione come `Mutex` e `RwLock` per proteggere l'accesso concorrente ai dati condivisi, e `Arc` (Atomic Reference Counting) per la condivisione sicura di dati tra thread.

---

## Parallelizzazione

```rust

use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("Thread figlio: {}", i);
        }
    });

    for i in 1..5 {
        println!("Thread principale: {}", i);
    }

    handle.join().unwrap();
}

```

---

## Parallelizzazione

Quando si crea un thread in Rust utilizzando `thread::spawn`, viene restituito un `JoinHandle`, che rappresenta il thread appena creato.

Dopo aver avviato un thread, il thread principale può continuare a eseguire altre operazioni. Per attendere che il thread figlio termini la sua esecuzione, si utilizza il metodo `join` sul `JoinHandle`.

**L'ordine di esecuzione tra il thread principale e il thread figlio non è garantito, poiché entrambi i thread vengono eseguiti in parallelo.**

---

## Parallelizzazione

Dal momento che in Rust la _ownership_ di un valore appartiene allo _scope_ in cui questo è stato creato, quando si crea un thread figlio bisogna prendere delle decisioni in merito alla condivisione dei dati tra il thread principale e il thread figlio.

-   Un dato può essere spostato (moved) nel thread figlio, trasferendone la proprietà al thread figlio stesso, e rendendolo non più accessibile dal thread principale;
-   Un dato può essere condiviso _in sola lettura_ utilizzando un puntatore intelligente come `Arc`, che consente a più thread di avere una referenza condivisa a un dato immutabile;
-   Un dato può essere condiviso _in lettura e scrittura_ tra i thread utilizzando `Arc<Mutex<T>>`, che consente a più thread di avere una referenza condivisa a un dato mutabile, proteggendo l'accesso concorrente tramite un mutex.

---

## Parallelizzazione

Per _spostare_ un dato dal thread principale al thread figlio, si utilizza la parola chiave `move` nella chiusura passata a `thread::spawn`.

```rust
let data = vec![1, 2, 3];

let handle = thread::spawn(move || {
    println!("Dati nel thread figlio: {:?}", data);
});

// `data` non è più accessibile dal thread principale

handle.join().unwrap();
```

---

## Parallelizzazione

Per _condividere in sola lettura_ un dato tra thread, si utilizza `Arc`.

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);

let data_clone = Arc::clone(&data);

let handle = thread::spawn(move || {
    println!("Dati nel thread figlio: {:?}", data_clone);
});

println!("Dati nel thread principale: {:?}", data);

handle.join().unwrap();
```

---

## Parallelizzazione

Per _condividere in lettura e scrittura_ un dato tra thread, si utilizza `Arc<Mutex<T>>`.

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
println!("Valore finale: {}", *data.lock().unwrap());
```

---

## Parallelizzazione

Affinché un dato possa essere condiviso tra thread in Rust, il tipo del dato deve implementare i trait `Send` e `Sync`.

-   Un tipo implementa il trait `Send` se può essere trasferito in modo sicuro tra thread. La maggior parte dei tipi primitivi e delle strutture dati standard in Rust implementano automaticamente `Send`.

-   Un tipo implementa il trait `Sync` se può essere condiviso in modo sicuro tra thread. In altre parole, un tipo è `Sync` se una referenza immutabile a quel tipo può essere condivisa tra più thread senza causare race conditions.

---

## Async Rust

Rust fornisce anche un modello di programmazione asincrona basato su "futures" (promesse di valori che saranno disponibili in futuro) e "async/await" per facilitare la scrittura di codice asincrono in modo simile al codice sincrono.

---

## Async Rust

Sebbene Rust definisca il supporto per la programmazione asincrona nel linguaggio stesso, l'implementazione effettiva delle funzionalità asincrone viene gestita tramite librerie esterne chiamate "runtime". Il runtime più popolare e considerato lo standard de facto per la programmazione asincrona in Rust è ["Tokio"](https://tokio.rs/).

```

cargo add tokio --features full

```

---

## Async Rust

Il principio di base della programmazione asincrona è che le operazioni che richiedono tempo (I/O, rete, ecc...) non bloccano l'esecuzione del programma, che può continuare a eseguire altre operazioni mentre attende il completamento di queste operazioni.

Quando l'operazione asincrona è completata, il runtime notifica il programma e consente di riprendere l'esecuzione del codice che dipende dal risultato dell'operazione.

---

## Async Rust

L'implementazione di un runtime asincrono prevede l'uso di un "event loop" (ciclo di eventi) che gestisce le operazioni asincrone e coordina l'esecuzione delle "futures".

L'event loop monitora lo stato delle operazioni asincrone e risveglia le "futures" quando i loro risultati sono disponibili.

---

## Async Rust

Il costrutto principale è dunque il `Future`, che rappresenta un'operazione asincrona che produrrà un valore in futuro. Le "futures" sono simili alle "Promise" in JavaScript.

Quando definiamo una funzione asincrona in Rust, essa restituisce automaticamente una "future".

```rust
async fn fetch_data() -> Result<String, Error> {}
```

Equivalente a:

```rust
fn fetch_data() -> impl Future<Output = Result<String, Error>> {}
```

---

## Async Rust

All'interno di una funzione `async` possiamo utilizzare la parola chiave `await` per sospendere l'esecuzione della funzione fino a quando la "future" non è completata.

```rust
async fn process_data() -> Result<(), Box<dyn Error>> {
    let data = fetch_data().await?;
    println!("Data received: {}", data);
    Ok(())
}
```

Da notare che `await` è una parola chiave che viene _concatenata_ all'espressione che produce la "future" da attendere, e se il risultato contenuto all'interno della "future" è un `Result`, possiamo utilizzare l'operatore `?` per propagare eventuali errori.

---

## Async Rust

Per eseguire il codice asincrono, dobbiamo avviare un runtime asincrono. Con Tokio, possiamo utilizzare la macro `#[tokio::main]` per creare automaticamente un runtime e avviare la funzione `main` come funzione asincrona.

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    process_data().await?;
    Ok(())
}
```

---

## Async Rust

La differenza tra codice asincrono e codice thread-based (basato su thread) è che il codice asincrono non crea nuovi thread per ogni operazione, ma utilizza un singolo thread (o un numero limitato di thread) per gestire molte operazioni asincrone in modo efficiente.

Entrambi i modelli hanno i loro vantaggi e svantaggi, e la scelta tra i due dipende dalle esigenze specifiche dell'applicazione.

---

## Async Rust

-   Il modello thread-based è più efficace per operazioni CPU-bound, poiché ogni thread può essere eseguito in parallelo su core separati della CPU.

-   Il modello asincrono è più efficace per operazioni I/O-bound, poiché consente di gestire molte operazioni in attesa senza bloccare l'esecuzione del programma, e anche per un numero elevato di connessioni simultanee, come nei server web (la creazione di un thread ha un overhead significativo in termini di memoria e tempo di creazione).

I due modelli possono essere combinati in un'applicazione per sfruttare i vantaggi di entrambi.

---

## Async Rust

Con Tokio è possibile, oltre che creare funzioni asincrone, creare task asincrone utilizzando `tokio::spawn`, che consente di eseguire una "future" in modo concorrente.

```rust
tokio::spawn(async move {
    42
});
```

---

## Async Rust

Quando si crea una task, la `JoinHandle` restituita da `tokio::spawn` può essere attesa per ottenere il risultato dell'operazione asincrona eseguita nella task.

```rust
let handle = tokio::spawn(async move {
    42
});

let result = handle.await?;
```

Il risultato di `handle.await` è un `Result` che indica se la task è terminata correttamente, con il suo valore restituito, o se si è verificato un errore di tipo `tokio::task::JoinError`.

---

## Async Rust

La differenza di sintassi tra `std::thread::spawn` e `tokio::spawn` è sottile ma importante: il primo accetta una closure normale, mentre il secondo accetta un _future_ (definito con `async move`).

```rust
// std::thread::spawn
let handle = std::thread::spawn(|| {
    // codice sincrono
});

// tokio::spawn
let handle = tokio::spawn(async move {
    // codice asincrono
});
```

---

## Async Rust

-   Una _closure_ è una funzione anonima che implementa uno o più dei trait `Fn`, `FnMut` o `FnOnce`.

-   Una _future_ è un oggetto che rappresenta un'operazione asincrona che produrrà un valore in futuro e implementa il trait `Future`, sul quale è possibile utilizzare la parola chiave `await` per attendere il completamento dell'operazione asincrona.

---

## Async Rust

La differenza principale tra `std::thread::spawn` e `tokio::spawn` è che il primo crea un nuovo thread di sistema, mentre il secondo crea una "task" asincrona gestita dal runtime di Tokio.

Questo significa che bisogna evitare di eseguire operazioni bloccanti all'interno di una "task" creata con `tokio::spawn`, poiché ciò potrebbe bloccare l'intero runtime asincrono, o almeno uno dei thread del pool di thread del runtime.

---

## Questioni aperte

I thread e la programmazione asincrona permettono di svolgere più attività contemporaneamente. Restano da affrontare:

- L'accordo tra i nodi su un'unica catena;
- L'esecuzione della produzione dei blocchi in un thread dedicato.
