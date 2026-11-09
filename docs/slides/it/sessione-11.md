---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 11

Il saldo, i trasferimenti e la console

---

## Spendere i fondi

Il nodo produce blocchi a cadenza regolare, ma non dispone di un modo per ricevere transazioni: i blocchi prodotti sono quindi vuoti.

Per poter utilizzare la blockchain è necessario:

- Conoscere i fondi a disposizione di una chiave pubblica;
- Costruire e firmare una transazione che li trasferisca;
- Inviare la transazione al nodo in esecuzione;
- Stabilire un compenso per chi la include in un blocco.

---

## Il modello UTXO

Nel modello **UTXO** (Unspent Transaction Output) la blockchain non registra il saldo di ciascun partecipante. Lo stato è rappresentato dall'insieme degli output non ancora spesi.

Una transazione consuma alcuni output esistenti, detti **input** della transazione, e ne crea di nuovi. Un output può essere speso una sola volta, e sempre per intero.

---

## Gli output

Un output deve indicare a chi appartiene un importo e a quanto ammonta. La chiave pubblica del destinatario è sufficiente a identificare il proprietario:

```rust
pub struct TransactionOutput {
    pub recipient: PublicKey,
    pub amount: u64,
}
```

---

## Gli input

Un input deve individuare l'output da spendere e dimostrare il diritto di farlo. Il riferimento è composto dall'hash della transazione che ha creato l'output e dalla sua posizione al suo interno, mentre la chiave pubblica e la firma identificano chi effettua la spesa:

```rust
pub struct TransactionInput {
    pub previous_tx_hash: Hash,
    pub output_index: u32,
    pub signature: Signature,
    pub public_key: PublicKey,
}
```

---

## La transazione

Una transazione raccoglie input e output, ed è identificata da un hash calcolato sul suo contenuto:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
}
```

Il metodo `TransactionInput::new` riceve l'hash della transazione e la posizione dell'output, la chiave pubblica e quella privata, e produce l'input firmato. Il metodo `Transaction::new` calcola l'hash della transazione a partire da input e output.

---

## L'insieme degli output

Per stabilire se un output è spendibile, il nodo deve poterlo ritrovare a partire dal riferimento contenuto in un input, e deve sapere se è già stato speso:

```rust
pub struct UtxoRef {
    pub transaction_hash: Hash,
    pub output_index: u32,
}

pub struct Utxo {
    pub output: TransactionOutput,
    pub spent_in_block: Option<u32>,
}

pub struct UtxoSet {
    pub utxos: HashMap<UtxoRef, Utxo>,
}
```

---

## Il saldo

Il saldo di una chiave pubblica non è memorizzato: si ottiene sommando gli importi dei suoi output non spesi.

Il primo passaggio consiste nel filtrare l'insieme degli output in base al proprietario. Il metodo restituisce anche i riferimenti, necessari per poter spendere gli output individuati:

```rust
pub fn unspent_for(&self, owner: &PublicKey) -> Vec<(&UtxoRef, &Utxo)> {
    self.utxos
        .iter()
        .filter(|(_, utxo)| !utxo.is_spent() && utxo.output.recipient == *owner)
        .collect()
}
```

---

## Il saldo

La struct `Blockchain` possiede l'insieme degli output, e può quindi calcolare il saldo di una chiave:

```rust
pub fn get_balance(&self, owner: &PublicKey) -> u64 {
    self.utxo_set
        .unspent_for(owner)
        .iter()
        .map(|(_, utxo)| utxo.output.amount)
        .sum()
}
```

---

## Esercizio

- Implementare `UtxoSet::unspent_for` e `Blockchain::get_balance`;
- Scrivere un test che crei una catena con un output da 100 assegnato a una chiave, aggiunga un blocco che lo spende inviando 30 a una seconda chiave e 70 alla prima, e verifichi i saldi delle due chiavi prima e dopo il blocco.

---

## Il resto

Dato che un output si spende per intero, l'importo degli input raramente coincide con quello da trasferire. L'eccedenza torna al mittente attraverso un ulteriore output, detto **resto**.

| Voce                               | Importo |
| ---------------------------------- | ------- |
| Input: output posseduto            | 100     |
| Output: destinatario               | 30      |
| Output: resto al mittente          | 65      |
| Differenza tra input e output      | 5       |

---

## La commissione

La differenza tra il totale degli input e il totale degli output costituisce la **commissione** della transazione.

La commissione non è un campo della transazione: si ricava dagli importi, e il nodo la calcola quando la transazione entra nella mempool, per poi registrarla nella relativa `MempoolEntry`.

Una commissione più alta rende la transazione più appetibile, dato che le entry della mempool sono selezionate per commissione decrescente.

---

## Il trasferimento

Il metodo `create_transfer` costruisce la transazione a partire dagli output non spesi del mittente. L'importo da coprire comprende la commissione.

Gli output si aggiungono agli input finché il loro totale non raggiunge l'importo richiesto:

```rust
let required = amount.checked_add(fee)?;
let mut inputs = Vec::new();
let mut total = 0;

for (utxo_ref, utxo) in self.utxo_set.unspent_for(&sender.public_key) {
    if total >= required {
        break;
    }

    // ...
}
```

---

## Il trasferimento

Ciascun output selezionato diventa un input firmato con la chiave privata del mittente:

```rust
inputs.push(TransactionInput::new(
    utxo_ref.transaction_hash,
    utxo_ref.output_index,
    &sender.public_key,
    &sender.private_key,
));
total += utxo.output.amount;
```

Il metodo restituisce un `Option<Transaction>`: il valore `None` indica che il trasferimento non può essere costruito. Il metodo `checked_add` restituisce `None` se la somma non è rappresentabile, e l'operatore `?` propaga tale valore.

---

## Il trasferimento

Se i fondi non sono sufficienti o l'importo complessivo è nullo, non si crea alcuna transazione:

```rust
if required == 0 || total < required {
    return None;
}
```

---

## Il trasferimento

In caso contrario, si crea l'output del destinatario e, se gli input superano l'importo richiesto, quello del resto:

```rust
let mut outputs = vec![TransactionOutput {
    recipient: recipient.clone(),
    amount,
}];

if total > required {
    outputs.push(TransactionOutput {
        recipient: sender.public_key.clone(),
        amount: total - required,
    });
}

Some(Transaction::new(inputs, outputs))
```

---

## Esercizio

Implementare il metodo `create_transfer` di `Blockchain`:

```rust
pub fn create_transfer(
    &self,
    sender: &KeyPair,
    recipient: &PublicKey,
    amount: u64,
    fee: u64,
) -> Option<Transaction>
```

Scrivere i test che verificano il caso con resto, il caso in cui gli input coincidono esattamente con l'importo richiesto e il caso in cui i fondi non sono sufficienti.

---

## Raggiungere il nodo

Il nodo non è ancora in grado di comunicare con altri processi, e l'unico canale disponibile è il terminale in cui viene eseguito.

Dopo l'avvio del consenso, il thread principale del comando `run` resta inattivo: può quindi dedicarsi alla lettura dello **standard input**, trasformando il terminale in una console del nodo.

---

## Lo stato condiviso

La console e il thread del consenso devono operare sulla stessa blockchain. Il tipo `Arc<Mutex<Blockchain>>` consente di condividerla: `Arc` permette a più thread di possedere il dato, e `Mutex` garantisce che vi acceda un solo thread alla volta.

Il consenso riceve una copia del riferimento, anche nel ramo della Proof of Authority, mentre la coppia di chiavi viene clonata per restare disponibile alla console:

```rust
ConsensusSettings::Dummy { wait } => consensus.start_consensus(
    DummyConsensus::new(key_pair.clone(), Duration::from_millis(wait)),
    Arc::clone(&blockchain),
),
```

---

## La lettura dei comandi

Il metodo `lines`, fornito dal trait `std::io::BufRead`, restituisce le righe digitate. Al termine della funzione `start` del comando `run`, ogni riga è passata a `execute` e il risultato viene mostrato sul terminale:

```rust
for line in io::stdin().lock().lines() {
    match line {
        Ok(line) => println!("{}", console::execute(&line, &blockchain, &key_pair)),
        Err(error) => println!("Invalid input: {}", error),
    }
}

loop {
    thread::park();
}
```

Il ciclo termina quando lo standard input viene chiuso, ad esempio se il nodo è eseguito in background. In tal caso `thread::park` mantiene attivo il processo.

---

## L'interpretazione dei comandi

La funzione `execute` divide la riga in parole e converte un eventuale errore in un messaggio. La costante `USAGE` contiene il testo con l'elenco dei comandi. La sua logica può essere verificata con un test, senza avviare il nodo:

```rust
pub fn execute(
    line: &str,
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    match dispatch(&words, blockchain, identity) {
        Ok(response) => response,
        Err(error) => format!("Error: {}", error),
    }
}
```

---

## L'interpretazione dei comandi

Il costrutto `match` può confrontare il contenuto di una slice attraverso gli **slice pattern**, che verificano il numero di elementi e assegnano un nome a ciascuno di essi:

```rust
fn dispatch(
    words: &[&str],
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
) -> Result<String, Box<dyn Error>> {
    match words {
        ["balance"] => Ok(balance(blockchain, &identity.public_key)),
        ["balance", address] => {
            Ok(balance(blockchain, &parse_public_key(address)?))
        }
        _ => Ok(String::from(USAGE)),
    }
}
```

---

## Il comando balance

Il metodo `lock` acquisisce l'accesso esclusivo alla blockchain. L'accesso viene rilasciato al termine dell'espressione, in modo da non rallentare il thread del consenso:

```rust
fn balance(blockchain: &Mutex<Blockchain>, owner: &PublicKey) -> String {
    blockchain.lock().unwrap().get_balance(owner).to_string()
}
```

---

## Esercizio

- Creare il modulo `console` del comando `run`, nel file `commands/run/console.rs`, e implementare le funzioni `execute`, `dispatch` e `balance`;
- Modificare il comando `run` affinché legga i comandi dallo standard input;
- Scrivere i test che verificano il saldo del nodo, il saldo di un'altra chiave, indicata in esadecimale, e il messaggio mostrato in caso di comando sconosciuto;
- Impostare nel file di genesi un importo positivo per la chiave del nodo, avviarlo e digitare il comando `balance`.

---

## Questioni aperte

Il nodo è ora in grado di mostrare i saldi e di costruire un trasferimento. Restano da affrontare:

- L'invio dei trasferimenti dalla console del nodo;
- La remunerazione di chi produce i blocchi.
