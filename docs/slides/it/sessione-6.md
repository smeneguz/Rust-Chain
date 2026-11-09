---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 6

Blocchi, mempool e creazione dei blocchi

---

## I blocchi

Le transazioni che vengono inviate alla rete vengono raccolte, secondo determinate regole, in dei **blocchi**.

Un blocco è una struttura dati che contiene un insieme di transazioni validate, un riferimento al blocco precedente nella catena (tramite l'hash del blocco precedente), un timestamp e altri metadati.

---

## I blocchi

Sebbene ogni blockchain possa avere logiche differenti e obiettivi differenti, la struttura dei blocchi generalmente prevede che siano presenti:

-   Un **indice** o **altezza** del blocco, che indica la posizione del blocco nella blockchain;
-   Un **hash del blocco precedente**, che collega il blocco corrente a quello precedente, garantendo l'integrità della catena;
-   Un **timestamp**, che indica il momento in cui il blocco è stato creato;
-   Un **elenco di transazioni**, che contiene tutte le transazioni incluse nel blocco;
-   Un **hash** del blocco corrente, calcolato in base al contenuto del blocco stesso;

---

## La verifica di un blocco

Ogni volta che un nodo riceve un nuovo blocco è opportuno che verifichi la validità del blocco, controllando:

-   Che l'hash del blocco precedente corrisponda all'hash del blocco precedente effettivamente presente nella catena;
-   Che tutte le transazioni contenute nel blocco siano valide e correttamente firmate;
-   Che il blocco non contenga transazioni duplicate o non valide;
-   Che gli _input_ delle transazioni siano effettivamente spendibili e non siano già stati spesi in transazioni precedenti;
-   Che l'hash del blocco sia calcolato correttamente in base al contenuto del blocco stesso;

---

## La blockchain

La blockchain, nella sua forma più semplice, è una struttura dati che contiene al suo interno l'_array_ di blocchi che ne fanno parte, e di solito anche altre strutture di supporto come ad esempio una mappa di _UTXO_ per verificare rapidamente la spendibilità degli input delle transazioni.

---

## La struttura del blocco

Il blocco contiene i dati che lo collegano alla catena e le transazioni incluse. I campi `author` e `signature` identificano chi lo ha prodotto:

```rust
pub struct Block {
    pub index: u32,
    pub hash: Hash,
    pub previous_block_hash: Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction>,
    pub author: PublicKey,
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

---

## L'hash del blocco

L'hash viene calcolato sui campi del blocco e sugli hash delle sue transazioni:

```rust
let mut hasher = ActiveCryptoHasher::new();

hasher.update(&index.to_le_bytes());
hasher.update(&previous_block_hash.as_bytes());
hasher.update(&timestamp.to_le_bytes());
hasher.update(&author.to_bytes());
hasher.update(&metadata.hash().as_bytes());

for tx in transactions {
    hasher.update(&tx.hash.as_bytes());
}

hasher.finalize()
```

---

## Esercizio

- Definire `Block` e l'enum `BlockMetadata`, con la sola variante `None`;
- Implementare `Block::new`, che acquisisce il timestamp, calcola l'hash e lo firma con la chiave dell'autore;
- Implementare `is_valid`, che ricalcola l'hash del blocco e controlla che non vi siano transazioni o input duplicati;
- Scrivere un test che crei due blocchi collegati e ne verifichi la validità.

---

## La catena

La struct `Blockchain` conserva i blocchi in ordine, e una mappa consente di ritrovarli a partire dall'hash:

```rust
pub struct Blockchain {
    id: String,
    blocks: Vec<Block>,
    block_by_hash: HashMap<Hash, usize>,
}
```

Il metodo `add_block` aggiunge un blocco solo se è valido, se la sua altezza segue quella dell'ultimo blocco e se il suo genitore è presente nella catena.

---

## I blocchi fuori ordine

Sulla rete un blocco può arrivare prima del proprio genitore. I blocchi non ancora collegabili vengono conservati, raggruppati per hash del genitore, e collegati appena possibile:

```rust
pending_blocks: HashMap<Hash, HashSet<Block>>,
```

Il numero di blocchi conservati per ciascun genitore è limitato, per evitare un consumo incontrollato di memoria.

---

## Esercizio

- Definire `Blockchain` e implementare `add_block`, `current_index`, `get_current_block` e `is_initialized`;
- Scrivere i test che verificano l'aggiunta del blocco di genesi e di più blocchi consecutivi;
- Aggiungere la gestione dei blocchi fuori ordine, e un test che aggiunga i blocchi in ordine inverso e verifichi la catena risultante.

---

## Gli output non spesi

Per verificare rapidamente se un input è spendibile, il nodo mantiene l'insieme degli output, con l'indicazione del blocco che li ha eventualmente spesi:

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

## L'aggiornamento dello stato

Un blocco accettato segna come spesi gli output referenziati dai suoi input, e aggiunge i propri:

```rust
for tx in &block.transactions {
    for input in &tx.inputs {
        self.mark_as_spent(&UtxoRef::from_input(input), block.index);
    }

    for (index, output) in tx.outputs.iter().enumerate() {
        self.add_utxo(
            UtxoRef {
                transaction_hash: tx.hash,
                output_index: index as u32,
            },
            output,
        );
    }
}
```

---

## Esercizio

- Definire `UtxoRef`, `Utxo` e `UtxoSet`, e implementare `update_utxos_for_block`;
- Aggiornare l'insieme a ogni blocco aggiunto alla catena;
- Rifiutare i blocchi i cui input fanno riferimento a output inesistenti o già spesi, e quelli le cui transazioni spendono più dei propri input.

---

## La Mempool

All'interno di ogni nodo della rete blockchain esiste una struttura dati chiamata **mempool** (abbreviazione di "memory pool"), il cui scopo è quello di raccogliere e memorizzare _temporaneamente_ le transazioni in arrivo dagli altri nodi.

---

## La Mempool

Quando un client propone una nuova transazione questa viene normalmente inviata al nodo a cui è connesso. Tale nodo, dopo aver verificato la validità della transazione, la inserisce nella propria mempool e la _propaga_ agli altri nodi della rete.

---

## La Mempool

Ogni nodo riceve le transazioni dagli altri nodi e, dopo averle verificate individualmente, le inserisce nella propria mempool per poi propagarle ulteriormente a tutti i nodi a cui è connesso, ad eccezione del nodo da cui ha ricevuto la transazione.

Non è detto che le mempool di tutti i nodi contengano le stesse transazioni, in quanto la propagazione delle transazioni può essere influenzata da vari fattori come la latenza di rete, le politiche di filtro dei nodi e la capacità della mempool stessa.

---

## La Mempool

La Mempool è fondamentale per il funzionamento della blockchain, in quanto viene utilizzata dai nodi che producono blocchi per selezionare le transazioni da includere nel blocco successivo.

Una volta che un blocco viene creato e aggiunto alla blockchain, le transazioni incluse in quel blocco vengono rimosse dalla mempool di tutti i nodi della rete non appena il blocco viene accettato da questi ultimi.

---

## La Mempool

La struttura della mempool deve quindi prevedere:

-   Un meccanismo efficiente per l'inserimento e la rimozione delle transazioni individuali;
-   Un modo per ordinare le transazioni in base a criteri specifici, come la priorità o le commissioni pagate;
-   Un sistema per gestire la capacità limitata della mempool, ad esempio rimuovendo le transazioni meno prioritarie quando lo spazio è esaurito;
-   Un metodo per rimuovere tutte le transazioni che sono state incluse in un blocco appena aggiunto alla blockchain;

---

## La Mempool

Una _entry_ della mempool non è semplicemente la transazione stessa, ma una struttura dati più complessa che contiene:

-   Una copia della transazione;
-   L'eventuale priorità della transazione, ad esempio basata sulle commissioni pagate, per facilitare l'ordinamento;
-   Il timestamp di quando la transazione è stata ricevuta;
-   Altri metadati in base alle esigenze specifiche della blockchain;

---

## La mempool nel codice

Una entry contiene la transazione, la commissione e il timestamp di ricezione. La commissione è la differenza tra il totale degli input e quello degli output:

```rust
pub struct MempoolEntry {
    pub tx: Transaction,
    pub fee: u64,
    pub timestamp: u128,
}

pub struct Mempool {
    pub entries: HashSet<MempoolEntry>,
}
```

Il metodo `get_pending_entries` restituisce le entry ordinate per commissione decrescente.

---

## Esercizio

- Definire `MempoolEntry` e `Mempool`, con i metodi `add_entry`, `get_pending_entries` e `remove_transactions_for_block`, limitando la dimensione massima;
- Aggiungere a `Blockchain` il metodo `add_transaction`, che calcola la commissione e inserisce la transazione nella mempool;
- Rimuovere dalla mempool le transazioni incluse in un blocco accettato;
- Scrivere un test che aggiunga una transazione alla mempool e ne verifichi la presenza.

---

## Creazione di blocchi

La creazione di un blocco è il processo mediante il quale un nodo della rete blockchain (spesso chiamato "miner", "signer" o "validator") raccoglie un insieme di transazioni dalla propria mempool, le organizza in un blocco e tenta di aggiungerlo alla blockchain esistente.

---

## Creazione di blocchi

Il processo di creazione di un blocco differisce a seconda dell'algoritmo di consenso utilizzato dalla rete blockchain. Tuttavia, i passaggi fondamentali sono generalmente i seguenti:

-   Selezione delle transazioni
-   Costruzione del blocco
-   Risoluzione del consenso
-   Aggiunta del blocco alla blockchain
-   Propagazione del blocco

---

## Creazione di blocchi

Quando un nodo decide di creare un nuovo blocco, inizia selezionando un elenco di transazioni dalla propria mempool. La selezione delle transazioni può essere basata su vari criteri, come le commissioni pagate dagli utenti, la dimensione delle transazioni o la loro priorità.

**Il criterio di selezione delle transazioni è lasciato alla discrezione dell'implementazione del nodo.**

---

## Creazione di blocchi

La selezione delle transazioni deve anche tenere in considerazione altri fattori, come la dimensione massima consentita per un blocco, un eventuale limite massimo al numero di transazioni o altri criteri specifici della rete (ad esempio il Gas Limit in Ethereum).

---

## Creazione di blocchi

Dopo aver selezionato le transazioni, il nodo costruisce il blocco includendo:

-   L'elenco delle transazioni selezionate;
-   Un riferimento al blocco precedente (hash del blocco precedente);
-   Un timestamp che indica il momento della creazione del blocco;
-   Altri metadati specifici della rete blockchain.

---

## Creazione di blocchi

In base all'algoritmo di consenso utilizzato, è anche possibile che il blocco debba includere altre informazioni.

-   Nel caso del _Proof of Work_ il blocco deve includere un valore chiamato "nonce" che viene utilizzato per risolvere il puzzle crittografico richiesto per aggiungere il blocco alla blockchain;

-   Nel caso del _Proof of Stake_ e _Proof of Authority_ il blocco potrebbe dover includere una firma digitale del nodo che lo ha creato o dell'account del validatore.

---

## Creazione di blocchi

Una volta terminata la costruzione del blocco includendo anche le informazioni richieste dall'algoritmo di consenso, il nodo procede ad aggiungere il blocco alla propria copia della blockchain e a propagare il nuovo blocco agli altri nodi della rete.

---

## Creazione di blocchi

Ad ogni passaggio della creazione del blocco, il nodo deve assicurarsi che tutte le regole e i vincoli della rete blockchain siano rispettati, come la validità delle transazioni incluse, la correttezza del formato del blocco e il rispetto delle politiche di consenso.

La creazione di un blocco valido non garantisce automaticamente che il blocco venga accettato dagli altri nodi della rete; questi ultimi devono comunque verificare la validità del blocco prima di aggiungerlo alla propria copia della blockchain.

---

## Creazione di blocchi

Alcuni algoritmi di consenso permettono inoltre il partizionamento temporaneo della catena, il che può portare a situazioni in cui più blocchi validi vengono creati contemporaneamente, richiedendo ulteriori meccanismi di risoluzione delle fork.

In questi casi, i nodi devono seguire regole specifiche per determinare quale blocco includere nella loro copia della blockchain, come ad esempio scegliere la catena più lunga o quella con la maggiore difficoltà cumulativa.

---

## Questioni aperte

Il nodo conserva la catena, gli output non spesi e le transazioni in attesa. Restano da affrontare:

- L'esecuzione di più operazioni nello stesso momento;
- Le regole con cui si stabilisce chi produce il blocco successivo.
