---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 2

Ownership e strutture dati

---

## Ownership e Borrowing

L'**ownership** è un concetto fondamentale in Rust che determina come la memoria viene gestita e come i dati vengono trasferiti tra le variabili.

In Rust, ogni valore è di proprietà di un'unica variabile alla volta. Quando un valore viene trasferito in un'altra variabile, la proprietà viene trasferita e la variabile originale non può più essere utilizzata. Quando il valore esce dallo _scope_, la memoria viene automaticamente liberata.

---

## Ownership e Borrowing

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = s1; // s1 non è più utilizzabile

    println!("{}", s1); // Errore: s1 non è più valido
}
```

In questo esempio, la proprietà della memoria della stringa "Hello" è inizialmente assegnata a `s1`. Quando `s1` viene assegnato a `s2`, la proprietà viene trasferita e `s1` non è più utilizzabile.

---

## Ownership e Borrowing

Il **borrowing** consente di accedere a un valore senza trasferirne la proprietà. In Rust, è possibile prendere in prestito un valore in modo immutabile o mutabile.

```rust
fn main() {
    let s1 = String::from("Hello");
    let s2 = &s1; // s2 prende in prestito s1

    println!("{}", s1); // s1 è ancora valido
    println!("{}", s2); // s2 è valido
}
```

In questo esempio, `s2` prende in prestito `s1` senza trasferirne la proprietà. Entrambe le variabili possono essere utilizzate senza problemi.

---

## Ownership e Borrowing

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &mut s1; // s2 prende in prestito s1 in modo mutabile

    s2.push_str(", World!"); // Modifica s1 attraverso s2

    println!("{}", s1);
}
```

In questo esempio, `s2` prende in prestito `s1` in modo mutabile. Solo una variabile può avere un prestito mutabile alla volta, il che significa che non è possibile avere borrowing immutabili e mutabili contemporaneamente.

---

## Ownership e Borrowing

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &mut s1;
    let s3 = &mut s1;
    // Errore: non è possibile avere più borrowing mutabili contemporaneamente

    println!("{s2}");
}
```

In questo esempio, si verifica un errore perché `s2` e `s3` cercano di prendere in prestito `s1` in modo mutabile contemporaneamente. Rust impedisce questa situazione per garantire la sicurezza della memoria.

---

## Ownership e Borrowing

Rust impedisce anche di avere borrowing mutabili e immutabili contemporaneamente attivi:

```rust
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &s1; // Prestito immutabile
    let s3 = &mut s1; // Errore!

    println!("{s2}");
}
```

In questo esempio, `s2` prende in prestito `s1` in modo immutabile, mentre `s3` cerca di prendere in prestito `s1` in modo mutabile. Rust impedisce questa situazione per garantire la sicurezza della memoria.

---

## Ownership e Borrowing

Quando creiamo l'istanza di una variabile, questa è valida solamente all'interno dello _scope_ in cui è stata creata. Quando l'istanza esce dallo _scope_, la memoria viene automaticamente liberata.

---

## Ownership e Borrowing

È tuttavia possibile spostare l'istanza in un altro _scope_ passandone la _ownership_:

```rust
fn create_string() -> String {
    let s = String::from("Hello");

    // La proprietà di s viene restituita
    s
}

fn main() {
    // La proprietà di s viene trasferita a s1
    let s1 = create_string();

    // s1 è valido
    println!("{}", s1);
}
```

---

## Esercizio

Correggere il seguente codice per farlo compilare correttamente:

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

Uno **slice** è un riferimento a una porzione di un array o di una stringa. Gli slice sono utili quando si desidera accedere a una parte di un array o di una stringa senza copiare i dati.

```rust
fn main() {
    let s = String::from("Hello, World!");

    // Borrowing immutabile dei primi 5 caratteri della stringa
    let slice = &s[0..5];

    println!("{}", slice); // Stampa "Hello"
}
```

---

## Slices

Uno slice può essere creato anche per gli array:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Borrowing immutabile dei primi 3 elementi dell'array
    let slice = &arr[0..3];

    // Stampa "[1, 2, 3]"
    println!("{:?}", slice);

    // :? è un formato di debug
}
```

---

## Slices

Quando si definisce uno slice è possibile omettere il secondo indice:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Borrowing immutabile degli ultimi 3 elementi dell'array
    let slice = &arr[2..];

    // Stampa "[3, 4, 5]"
    println!("{:?}", slice);
}
```

In questo caso, lo slice contiene tutti gli elementi dell'array a partire dall'indice 2 fino alla fine dell'array.

---

## Slices

Se si vuole creare uno slice che contenga tutti gli elementi dell'array, è possibile omettere entrambi gli indici:

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Borrowing immutabile di tutti gli elementi dell'array
    let slice = &arr[..];

    // Stampa "[1, 2, 3, 4, 5]"
    println!("{:?}", slice);
}
```

---

## Slices

L'uso di uno slice che contiene l'intero array è utile in quanto il tipo dello slice non ha una lunghezza nota a compile-time ed è dunque più versatile quando va passato come parametro a una funzione.

Sebbene Rust sia tipicamente in grado di coercere il tipo di un riferimento a un array in uno slice, è buona norma utilizzare gli slice per evitare confusione.

---

## Slices

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Borrowing immutabile di tutti gli elementi dell'array
    let slice = &arr[..];

    // Passa lo slice alla funzione
    print_slice(slice);
}

fn print_slice(slice: &[i32]) {
    for &item in slice {
        println!("{}", item);
    }
}
```

---

## Esercizio

Scrivere la funzione `sum_even`, che accetta uno slice di `i32` e restituisce la somma di tutti i numeri pari presenti nello slice.

```rust
let result = sum_even(&[1, 2, 3, 4, 5, 6]);
println!("La somma dei numeri pari è: {}", result); // 12
```

---

## Structs

Le **structs** sono un modo per definire strutture dati in Rust. Ogni struct può contenere diversi campi, ognuno con un tipo specifico. Le structs sono simili alle classi in altri linguaggi di programmazione, ma non supportano l'ereditarietà.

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

    println!("Nome: {}, Età: {}", person.name, person.age);
}
```

---

## Structs

Quando si crea l'_istanza_ di una struct, se l'istanza è immutabile allora lo sono anche tutti i campi della struct. Se si desidera modificare un campo di una struct, è necessario dichiarare l'istanza come mutabile:

```rust
// ...
fn main() {
    let mut person = Person {
        name: String::from("Alice"),
        age: 30,
    };

    person.age += 1; // Modifica il campo age

    println!("Nome: {}, Età: {}", person.name, person.age);
}
```

---

## Structs

L'istanza di una struct può essere spostata in un'altra variabile, trasferendo la proprietà dei campi:

```rust
fn create_person(name: &str, age: u32) -> Person {
    let person = Person {
        name: String::from(name),
        age: age,
    };

    // La ownership di person viene restituita
    person
}
```

---

## Structs

Quando si crea una struct è possibile inizializzare i campi con una variabile avente lo stesso nome del campo:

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

Se si vuole creare una nuova struct a partire da un'altra, è possibile utilizzare la _struct update syntax_:

```rust
fn main() {
    let person1 = create_person(String::from("Alice"), 30);

    // Crea una nuova struct a partire da person1
    let person2 = Person {
        name: String::from("Bob"),
        ..person1
    };

    println!("Nome: {}, Età: {}", person2.name, person2.age);
}
```

---

## Structs

**Attenzione**: quando si utilizza la _struct update syntax_, i campi non primitivi della struct originale vengono _spostati_ nella nuova struct. Tali campi non saranno quindi più disponibili nella struct originale.

---

## Esercizio

-   Creare una struct `Rectangle` che rappresenta un rettangolo con i campi `width` e `height` di tipo `f64`.

-   Creare una funzione `create_rectangle` che accetta i parametri `width` e `height` e restituisce un'istanza di `Rectangle`.

-   Creare una funzione `area` che accetta un'istanza di `Rectangle` e restituisce l'area del rettangolo.

---

## Structs

Le struct possono anche essere create con campi senza nome, andando quindi a emulare una tupla, ma dando un nome alla struttura che questa definisce:

```rust
struct Point(i32, i32);

fn main() {
    let point = Point(10, 20);

    println!("x: {}, y: {}", point.0, point.1);
}
```

Queste struct hanno il nome di _tuple struct_ e sono utili quando si desidera definire un tipo che rappresenta una tupla con un significato specifico.

---

## Structs

Se si crea una struct senza campi, questa viene definita come _unit struct_:

```rust
struct Unit;

fn main() {
    let unit = Unit;

    println!("Unit struct created!");
}
```

Queste struct sono utili quando si desidera definire un tipo senza alcun dato associato, ad esempio per implementare un trait o come segnaposto in una collezione.

---

## Esercizio

-   Creare una tuple struct `Point` che rappresenta un punto in uno spazio bidimensionale con due campi di tipo `f64`, ed una funzione `create_point` che accetta i parametri `x` e `y` e restituisce un'istanza di `Point`.

-   Creare una funzione `distance` che accetta due istanze di `Point` e restituisce la distanza tra i due punti utilizzando la formula della distanza euclidea.

-   Creare una struct `Circle` che rappresenta un cerchio con un campo `center` di tipo `Point` e un campo `radius` di tipo `f64`.

-   Creare una funzione `create_circle` che accetta un'istanza di `Point` e un `radius` e restituisce un'istanza di `Circle`.

---

## Structs

Su una struct è possibile implementare dei metodi, che sono funzioni associate a una struct. I metodi sono definiti all'interno di un blocco `impl` e possono accedere ai campi della struct.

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

Quando un metodo definito all'interno di un blocco `impl` riceve come parametro un riferimento a `self`, oppure `self` stesso, questo viene considerato un metodo di istanza.

In questo caso, il metodo può accedere ai campi della struct e modificarli se `self` è mutabile.

```rust
impl Person {
    fn set_age(&mut self, age: u32) {
        self.age = age;
    }
}
```

---

## Structs

Quando un metodo definito all'interno di un blocco `impl` non riceve come parametro un riferimento a `self`, oppure `self` stesso, questo viene considerato un metodo statico.

Tali metodi vengono invocati direttamente sulla struct e non su un'istanza di essa. Possono essere utilizzati per creare nuovi oggetti o per eseguire operazioni statiche.

```rust
impl Person {
    fn new(name: String, age: u32) -> Person {
        Person { name, age }
    }
}
```

---

## Structs

L'invocazione di metodi di istanza avviene tramite il simbolo `.`, mentre quelli statici vengono invocati direttamente sulla struct attraverso il simbolo `::`:

```rust
fn main() {
    let mut person = Person::new(String::from("Alice"), 30);

    person.greet(); // Invoca il metodo greet
    person.set_age(31); // Invoca il metodo set_age
}
```

---

## Esercizio

-   Modificare la struct `Rectangle` affinché includa le funzioni `create_rectangle`, ed `area` come metodi della struct.

-   Modificare la struct `Point` affinché includa le funzioni `create_point` e `distance` come metodi della struct.

-   Modificare la struct `Circle` affinché includa la funzione `create_circle` come metodo della struct.

> Nota: le funzioni `create_rectangle`, `create_point` e `create_circle` possono essere chiamate `new`, in modo da seguire la convenzione di Rust per i metodi di creazione di nuove istanze.

---

## Questioni aperte

La gestione della memoria e le struct permettono di modellare dati composti. Restano da affrontare:

- La rappresentazione di un valore che può assumere forme diverse;
- L'organizzazione del codice in moduli;
- Le collezioni di dimensione variabile.
