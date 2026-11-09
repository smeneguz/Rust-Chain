---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 12

L'invio delle transazioni e la remunerazione dei validatori

---

## Inviare una transazione

La console del nodo consente di consultare i saldi, e la blockchain è in grado di costruire un trasferimento firmato.

Resta da aggiungere il comando che invia il trasferimento alla mempool, e da stabilire un compenso per chi lo include in un blocco.

---

## Il comando send

Il comando `send <chiave pubblica> <importo> <commissione>` aggiunge una nuova forma al `match`. La funzione `send` riceve la blockchain, l'identità del nodo, la chiave del destinatario e i due importi come `u64`, e restituisce una stringa. Il metodo `parse` converte le parole in numeri, e l'operatore `?` trasforma un valore non valido in un errore:

```rust
["send", recipient, amount, fee] => Ok(send(
    blockchain,
    identity,
    &parse_public_key(recipient)?,
    amount.parse()?,
    fee.parse()?,
)),
```

---

## Il comando send

La transazione è costruita con l'identità del nodo e aggiunta alla mempool, da cui il consenso la selezionerà per il blocco successivo:

```rust
let mut blockchain = blockchain.lock().unwrap();

let Some(transaction) =
    blockchain.create_transfer(identity, recipient, amount, fee)
else {
    return String::from("Unable to create the transfer: insufficient funds");
};

let hash = transaction.print_hash();

if !blockchain.add_transaction(transaction) {
    return format!("Transaction {} rejected", hash);
}

format!("Transaction {} added to the mempool", hash)
```

---

## Esercizio

- Implementare il comando `send`, aggiornare il testo di `USAGE` e scrivere i test che verificano l'aggiunta alla mempool, il messaggio mostrato in caso di fondi insufficienti e quello mostrato in caso di importo non valido;
- Impostare nel file di genesi un importo positivo per la chiave del nodo;
- Generare una seconda coppia di chiavi, avviare il nodo e trasferire dei fondi alla sua chiave pubblica, indicata senza virgolette;
- Attendere il blocco successivo e controllare i saldi delle due chiavi.

---

## Esercizio

Portare il block time ad alcuni secondi, per avere il tempo di digitare i comandi. Riavviare il nodo, in modo da disporre di un solo output, e inviare due trasferimenti di importo diverso prima che venga prodotto il blocco successivo.

Eseguire il nodo con `RUST_LOG=info`, e osservare i saldi e l'altezza della catena. Cosa accade ai blocchi successivi?

---

## Due spese dello stesso output

Un output resta non speso finché un blocco non lo consuma. Il secondo trasferimento seleziona quindi lo stesso output del primo: le due transazioni, prese singolarmente, sono corrette e la mempool le accetta entrambe.

Il blocco che le contiene è però rifiutato, perché lo stesso output compare due volte tra gli input.

---

## Due spese dello stesso output

Le transazioni restano nella mempool, e il validatore costruisce il blocco successivo con lo stesso contenuto, che è a sua volta rifiutato. La catena non avanza più.

Lo stesso effetto si ottiene inviando due volte la medesima transazione.

La mempool deve quindi accettare **una sola transazione in attesa per ciascun output**: si mantiene la prima ricevuta e quelle successive sono rifiutate.

---

## Gli output impegnati

Il metodo `is_output_reserved` di `Mempool` stabilisce se un output è utilizzato da una transazione in attesa:

```rust
pub fn is_output_reserved(&self, input: &TransactionInput) -> bool {
    let output = UtxoRef::from_input(input);

    self.entries
        .iter()
        .flat_map(|entry| &entry.tx.inputs)
        .any(|pending| UtxoRef::from_input(pending) == output)
}
```

Il metodo `flat_map` unisce in un'unica sequenza gli input di tutte le transazioni in attesa.

---

## Gli output impegnati

Il controllo si aggiunge al metodo `add_transaction` di `Blockchain`, dopo la chiamata a `check_transaction`:

```rust
if tx
    .inputs
    .iter()
    .any(|input| self.mempool.is_output_reserved(input))
{
    return false;
}
```

Il controllo non può far parte di `check_transaction`, che si applica anche alle transazioni già presenti nella mempool: ciascuna risulterebbe in conflitto con se stessa.

---

## Esercizio

- Implementare `is_output_reserved` e il controllo in `add_transaction`;
- Scrivere i test che verificano il rifiuto di una seconda transazione sullo stesso output e di una transazione ricevuta due volte;
- Ripetere l'invio dei due trasferimenti e verificare che il secondo venga rifiutato e che la catena continui ad avanzare.

---

## Discussione

I validatori impiegano risorse per mantenere attivo il proprio nodo e produrre i blocchi.

- Quali sono le fonti possibili per un compenso?
- Il compenso dovrebbe aumentare la quantità di fondi in circolazione?
- Cosa cambia tra una rete di validatori noti e una rete aperta, in cui la produzione dei blocchi ha un costo elevato?

---

## La remunerazione

Il compenso di chi produce un blocco può provenire da due fonti:

| Fonte           | Origine dei fondi                 | Effetto sulla quantità in circolazione |
| --------------- | --------------------------------- | -------------------------------------- |
| **Ricompensa**  | Creati con il blocco              | Aumenta a ogni blocco                  |
| **Commissioni** | Pagati da chi invia le transazioni | Invariata                              |

La ricompensa ha lo scopo di ripagare un costo elevato e di attrarre partecipanti in una rete aperta.

---

## La remunerazione

Nella Proof of Authority i validatori sono noti e la produzione di un blocco non comporta un costo computazionale significativo. Una ricompensa non è dunque necessaria per attrarre partecipanti.

L'implementazione remunera i validatori con le sole **commissioni** delle transazioni incluse nel blocco. La quantità di fondi in circolazione resta quindi quella stabilita dal file di genesi.

---

## Il pagamento delle commissioni

Le commissioni sono assegnate attraverso una transazione **coinbase**, ovvero una transazione priva di input, inserita in prima posizione nel blocco, il cui unico output è destinato al validatore.

Un blocco privo di commissioni non contiene alcuna coinbase, per evitare la creazione di output di importo nullo.

---

## Il pagamento delle commissioni

Il metodo `create_block` della Proof of Authority riceve le entry della mempool, ciascuna con la propria commissione:

```rust
let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
let mut transactions = Vec::new();

if fees > 0 {
    transactions.push(Transaction::new(
        vec![],
        vec![TransactionOutput {
            recipient: signer.public_key.clone(),
            amount: fees,
        }],
    ));
}

transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));
```

---

## Esercizio

- Modificare `create_block` della Proof of Authority affinché paghi le commissioni al validatore;
- Scrivere un test che includa un trasferimento in un blocco e verifichi i saldi di mittente, destinatario e validatore;
- Avviare un nodo validatore e trasferire dei fondi a un'altra chiave con una commissione.

Il nodo è sia il mittente sia il validatore: quale variazione del saldo ci si aspetta?

---

## Esercizio

Con un solo validatore, eseguire due trasferimenti con la stessa commissione, attendendo un blocco dopo ciascuno di essi.

Confrontare il saldo finale del nodo con il valore atteso. Dove è finita la differenza? Il log prodotto con `RUST_LOG=debug` può fornire un indizio.

---

## Le coinbase identiche

L'hash di una transazione dipende dai suoi input e dai suoi output. Una coinbase non ha input: se lo stesso validatore riceve due volte la stessa somma, le due coinbase hanno lo stesso hash.

Gli output delle due transazioni hanno quindi lo stesso riferimento, composto da hash e posizione. L'insieme degli output conserva il primo e ignora il secondo, e il pagamento va perso.

---

## Le coinbase identiche

Il problema si è verificato anche in Bitcoin, dove nel 2010 due coppie di blocchi contenevano coinbase identiche. La proposta **BIP 34** ha reso obbligatoria l'indicazione dell'altezza del blocco all'interno della coinbase.

Lo stesso principio può essere applicato aggiungendo alla transazione un campo, valorizzato solo per le coinbase e incluso nel calcolo dell'hash:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub coinbase_block_index: Option<u32>,
}
```

---

## Una coinbase per ogni blocco

Il metodo `create_hash` riceve il nuovo valore come ultimo parametro, e lo aggiunge ai dati su cui calcolare l'hash, dopo gli output:

```rust
if let Some(block_index) = coinbase_block_index {
    hasher.update(&block_index.to_le_bytes());
}
```

---

## Una coinbase per ogni blocco

Un nuovo costruttore crea la coinbase di un determinato blocco:

```rust
pub fn coinbase(block_index: u32, outputs: Vec<TransactionOutput>) -> Self {
    let inputs = vec![];

    Transaction {
        hash: Self::create_hash(&inputs, &outputs, Some(block_index)),
        inputs,
        outputs,
        coinbase_block_index: Some(block_index),
    }
}
```

---

## Una coinbase per ogni blocco

Il metodo `create_block` utilizza il nuovo costruttore, a cui passa l'altezza del blocco che sta creando:

```rust
transactions.push(Transaction::coinbase(
    index,
    vec![TransactionOutput {
        recipient: signer.public_key.clone(),
        amount: fees,
    }],
));
```

---

## Esercizio

- Aggiungere il campo `coinbase_block_index`, il costruttore `Transaction::coinbase`, l'inizializzazione del campo in `Transaction::new` e il suo utilizzo in `create_block`;
- Scrivere un test che verifichi che due coinbase con gli stessi output e blocchi diversi abbiano hash diversi;
- Scrivere un test che paghi due volte lo stesso validatore con la stessa commissione e ne verifichi il saldo.

---

## Questioni aperte

Il nodo è ora in grado di ricevere transazioni, includerle nei blocchi e remunerare chi li produce. Restano da affrontare:

- La conservazione della catena quando il nodo viene arrestato;
- La comunicazione tra i nodi, necessaria per condividere transazioni e blocchi;
- La verifica del rispetto dei turni nei blocchi prodotti.
