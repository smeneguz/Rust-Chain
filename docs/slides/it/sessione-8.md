---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 8

Il consenso

---

## Il consenso

La blockchain descritta finora prevede un singolo nodo, che raccoglie le transazioni nella mempool e le organizza in blocchi da aggiungere alla catena.

In una rete composta da più nodi, ciascun nodo mantiene la propria mempool e una copia della blockchain. La scelta dei blocchi da aggiungere richiede quindi delle regole condivise tra i nodi.

---

## Il consenso

Due nodi possono produrre contemporaneamente due blocchi alla stessa altezza, ad esempio 100, contenenti transazioni diverse.

Anche se entrambi i blocchi sono ben formati, i nodi devono applicare delle regole per stabilire quale includere nella propria copia della blockchain. Tali regole devono permettere ai nodi di concordare sulla scelta senza dipendere da un'autorità centrale.

---

## Il consenso

Un **algoritmo di consenso** è l'insieme di regole che permette ai nodi di una rete distribuita di accordarsi su un unico stato condiviso.

In una blockchain, le regole di consenso definiscono:

- Il diritto di produrre il prossimo blocco;
- Il momento in cui il blocco può essere prodotto;
- Le verifiche con cui gli altri nodi possono accertare il diritto del produttore;
- Il criterio di scelta della catena in presenza di più versioni.

---

## Il consenso

Il funzionamento dell'algoritmo deve tenere conto delle condizioni in cui i nodi comunicano e partecipano alla rete:

- I messaggi possono arrivare in ritardo, fuori ordine o non arrivare affatto;
- I nodi possono spegnersi o riavviarsi in qualunque momento;
- Gli orologi dei nodi non sono sincronizzati;
- Alcuni nodi possono comportarsi in modo volutamente scorretto.

---

## Guasti bizantini

Lo spegnimento di un nodo rappresenta un **guasto semplice**, in cui il nodo interrompe la propria partecipazione alla rete senza inviare informazioni false.

Un **guasto bizantino** si verifica quando un nodo invia informazioni false, comunica messaggi diversi a peer diversi o viola deliberatamente le regole del protocollo. Il termine deriva dal _problema dei generali bizantini_, descritto da Lamport, Shostak e Pease nel 1982.

Una blockchain pubblica deve poter funzionare anche in presenza di partecipanti ostili.

---

## Safety e liveness

Un algoritmo di consenso deve soddisfare due tipi di proprietà:

- **Safety** (sicurezza): due nodi onesti non devono considerare definitivi due blocchi diversi alla stessa altezza;
- **Liveness** (vitalità): la catena deve continuare ad avanzare e le transazioni devono essere incluse.

In presenza di un partizionamento della rete, in cui gruppi di nodi non riescono a comunicare tra loro, può essere necessario rinunciare temporaneamente a una delle due proprietà. La scelta dipende dall'algoritmo di consenso utilizzato.

---

## Identità dei partecipanti

In una rete aperta, un attaccante può creare un numero elevato di nodi. Un sistema che assegna un voto a ciascun nodo permetterebbe quindi all'attaccante di controllare la votazione attraverso un attacco di tipo _Sybil_, in cui una sola entità crea molteplici identità false.

La partecipazione al consenso deve quindi essere associata a una risorsa che l'attaccante non possa moltiplicare facilmente.

---

## Le principali famiglie

| Algoritmo              | La risorsa scarsa      | Esempi                       |
| ---------------------- | ---------------------- | ---------------------------- |
| **Proof of Work**      | Potenza di calcolo     | Bitcoin                      |
| **Proof of Stake**     | Capitale immobilizzato | Ethereum (dal 2022), Cardano |
| **Proof of Authority** | Identità riconosciuta  | Reti private, testnet        |
| **BFT classici**       | Appartenenza nota      | PBFT, Tendermint             |

I protocolli BFT classici richiedono più round di voto tra i validatori e tollerano fino a `f` nodi bizantini su `3f + 1`.

---

## Finalità

La **finalità** indica quando un blocco può essere considerato irreversibile.

- Nella Proof of Work è **probabilistica**: ogni blocco aggiunto sopra una transazione rende meno probabile il suo annullamento;
- Nei protocolli BFT è **deterministica**: una volta raggiunto il quorum, il blocco è definitivo.

---

## Dalla teoria all'implementazione

La creazione di un blocco prevede la selezione delle transazioni, la costruzione del blocco, la risoluzione del consenso, l'aggiunta alla catena e la propagazione agli altri nodi.

Il codice che realizza queste fasi viene costruito a partire da un **algoritmo fittizio**: privo di regole su chi può produrre i blocchi, permette di concentrarsi sulle operazioni comuni a qualunque algoritmo di consenso.

---

## L'algoritmo fittizio

L'algoritmo fittizio segue due sole regole:

- Il nodo produce un blocco a intervalli di tempo regolari, indipendentemente dal contenuto della mempool;
- Il blocco viene firmato con una coppia di chiavi generata all'avvio del nodo.

Un algoritmo di questo tipo non può funzionare in una rete di più nodi, ma richiede tutte le operazioni e le strutture dati necessarie agli algoritmi reali.

---

## Il contenuto e il collegamento dei blocchi

Un blocco raccoglie delle transazioni e deve occupare una posizione precisa all'interno della catena. Il codice rappresenta questi due concetti attraverso i tipi `Transaction` e `Hash`:

- `Transaction` è l'unità di contenuto di un blocco: le transazioni sono le modifiche di stato di cui la rete deve stabilire l'ordine;
- `Hash` è l'impronta crittografica di un dato: ogni blocco riporta l'hash del blocco precedente, e questo riferimento determina l'ordine dei blocchi nella catena.

---

## L'identità del produttore

Un nodo deve poter accertare chi ha prodotto un blocco, senza affidarsi a quanto dichiarato dal nodo che glielo ha inviato. Il riconoscimento del produttore richiede la crittografia a chiave pubblica:

- `PublicKey` identifica il produttore all'interno del blocco, e può essere nota a tutti i nodi;
- `PrivateKey` permette di firmare i blocchi, e deve restare segreta;
- `KeyPair` raggruppa le due chiavi di un nodo, che vengono utilizzate insieme;
- `Signature` permette a chi conosce la chiave pubblica di controllare la firma del blocco.

---

## L'algoritmo crittografico

Le chiavi e le firme possono essere realizzate con algoritmi diversi, la cui scelta è una decisione progettuale della blockchain.

Il tipo `ActiveCryptoBackend` rappresenta l'algoritmo scelto al momento della compilazione, e fornisce le operazioni di generazione delle chiavi, firma e verifica. Il codice del consenso utilizza questo tipo, e non dipende quindi dall'algoritmo in uso.

---

## Il blocco

Un blocco contiene i dati che lo collegano alla catena e le transazioni incluse:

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

Il campo `index` rappresenta l'altezza del blocco. I campi `author` e `signature` identificano il nodo che lo ha prodotto, mentre `metadata` contiene le informazioni specifiche dell'algoritmo di consenso.

---

## Il blocco

Un blocco viene creato attraverso il metodo `Block::new`:

```rust
pub fn new(
    index: u32,
    previous_block_hash: Hash,
    transactions: Vec<Transaction>,
    metadata: BlockMetadata,
    author: &PublicKey,
    private_key: &PrivateKey,
) -> Self
```

Il metodo acquisisce il timestamp corrente, calcola l'hash del blocco e lo firma con la chiave privata dell'autore.

L'enum `BlockMetadata` prevede una variante per ogni algoritmo di consenso. L'algoritmo fittizio utilizza la variante `BlockMetadata::None`.

---

## La mempool

Una entry della mempool contiene una copia della transazione, la commissione pagata e il timestamp di ricezione:

```rust
pub struct MempoolEntry {
    pub tx: Transaction,
    pub fee: u64,
    pub timestamp: u128,
}
```

Il metodo `get_pending_entries` della struct `Mempool` restituisce le entry in attesa, ordinate per commissione decrescente.

---

## La blockchain

La struct `Blockchain` contiene la catena e la mempool del nodo. Il consenso interagisce con essa attraverso i seguenti metodi:

| Metodo              | Utilizzo nel consenso                                |
| ------------------- | ---------------------------------------------------- |
| `get_mempool`       | Fornisce le transazioni candidate per il blocco      |
| `current_index`     | Permette di calcolare l'altezza del nuovo blocco     |
| `get_current_block` | Fornisce l'hash a cui collegare il nuovo blocco      |
| `is_initialized`    | Indica se esiste un blocco a cui collegarsi          |
| `add_block`         | Registra nella catena il blocco prodotto             |

---

## Le operazioni del consenso

Un algoritmo di consenso deve svolgere le seguenti operazioni:

- Selezionare le transazioni da includere nel blocco;
- Costruire il blocco;
- Verificare che il blocco rispetti le regole dell'algoritmo;
- Stabilire quando il nodo può produrre un blocco;
- Attendere tra un controllo e il successivo.

Ogni algoritmo svolge queste operazioni in modo diverso, ma il nodo deve poterle invocare senza conoscere l'algoritmo in uso. In Rust questo contratto si esprime attraverso un trait.

---

## Il trait `ConsensusAlgorithm`

Il trait viene definito all'interno di un nuovo modulo `consensus`, e sarà completato un'operazione alla volta:

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    // ...
}
```

Il vincolo `Send + 'static` consente di trasferire l'algoritmo all'interno di un thread dedicato: `Send` indica che il valore può essere spostato tra thread, mentre `'static` indica che non contiene riferimenti a dati con una durata limitata.

L'implementazione dell'algoritmo fittizio prende il nome di `DummyConsensus`, e viene costruita di pari passo con il trait.

---

## La selezione delle transazioni

Il criterio di selezione delle transazioni è a discrezione del nodo e non dipende dall'algoritmo di consenso. Il trait può quindi fornire un'implementazione di default, che prende le entry ordinate per commissione fino a un massimo di `MAX_TRANSACTIONS_PER_BLOCK`:

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    fn select_mempool_entries_for_block(&self, mempool: &Mempool) -> Vec<MempoolEntry> {
        let mut entries = mempool.get_pending_entries();

        entries.truncate(MAX_TRANSACTIONS_PER_BLOCK);

        entries
    }
}
```

L'implementazione di default può essere sovrascritta dagli algoritmi che richiedono un criterio di selezione diverso.

---

## La costruzione del blocco

La costruzione del blocco riceve l'altezza, l'hash del blocco precedente e le transazioni selezionate. L'operazione può fallire, e ogni algoritmo definisce i propri errori attraverso un tipo associato:

```rust
pub trait ConsensusAlgorithmError {}

pub trait ConsensusAlgorithm: Send + 'static {
    type Error: ConsensusAlgorithmError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, Self::Error>;
}
```

---

## La struct `DummyConsensus`

L'algoritmo fittizio conserva la coppia di chiavi con cui firma i blocchi, generata alla creazione della struct:

```rust
pub struct DummyConsensusError;
impl ConsensusAlgorithmError for DummyConsensusError {}

pub struct DummyConsensus {
    author: KeyPair,
}

impl DummyConsensus {
    pub fn new() -> Self {
        Self {
            author: ActiveCryptoBackend::generate_keypair(),
        }
    }
}
```

---

## La costruzione del blocco

L'algoritmo fittizio raccoglie le transazioni dalle entry selezionate e crea il blocco:

```rust
fn create_block(
    &self,
    index: u32,
    previous_block_hash: Hash,
    mempool_entries: Vec<MempoolEntry>,
) -> Result<Block, Self::Error> {
    let transactions = mempool_entries.into_iter().map(|entry| entry.tx).collect();

    Ok(Block::new(
        index,
        previous_block_hash,
        transactions,
        BlockMetadata::None,
        &self.author.public_key,
        &self.author.private_key,
    ))
}
```

---

## La verifica del blocco

Ogni algoritmo di consenso definisce le regole che un blocco deve rispettare:

```rust
fn verify_block(&self, block: &Block) -> bool;
```

L'algoritmo fittizio non introduce regole proprie, e si limita a richiamare il metodo `is_valid` del blocco:

```rust
fn verify_block(&self, block: &Block) -> bool {
    block.is_valid()
}
```

---

## La decisione di produrre un blocco

La decisione di produrre un blocco è l'operazione che più distingue un algoritmo di consenso dagli altri:

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool;
```

L'algoritmo fittizio produce un blocco a ogni controllo, a condizione che la catena contenga almeno il blocco di genesi, a cui collegare il nuovo blocco:

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
    blockchain.is_initialized()
}
```

---

## L'attesa

Tra un controllo e il successivo il nodo deve sospendere l'esecuzione, per non occupare inutilmente la CPU:

```rust
fn wait(&mut self);
```

Nell'algoritmo fittizio l'attesa svolge la funzione di timer: la durata, aggiunta come parametro di `DummyConsensus::new` e conservata nel campo `step_duration`, determina l'intervallo tra un blocco e il successivo:

```rust
fn wait(&mut self) {
    sleep(self.step_duration);
}
```

---

## Esercizio

- Creare il modulo `consensus` e definire il trait `ConsensusAlgorithm`, con il metodo di default `select_mempool_entries_for_block`;
- Implementare il trait per la struct `DummyConsensus`;
- Scrivere un test che invochi `create_block` e verifichi che il blocco ottenuto contenga le transazioni ricevute.

---

## Il ciclo di produzione

Il ciclo di produzione di un blocco prevede una sequenza di operazioni comune agli algoritmi:

1. Decidere se è il momento di produrre un blocco;
2. Selezionare le transazioni;
3. Costruire il blocco;
4. Verificare il blocco ottenuto;
5. Aggiungerlo alla catena.

La condizione che determina se il nodo può produrre un blocco dipende dall'algoritmo di consenso utilizzato. La sequenza può quindi essere definita una sola volta all'interno del trait.

---

## Il ciclo di produzione

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    // ...

    fn step(&mut self, blockchain: &mut Blockchain) {
        if self.should_produce_block(blockchain) {
            self.produce_block(blockchain);
        }
    }
}
```

Il metodo `step` richiama `produce_block` quando `should_produce_block` restituisce `true`. Ciascun algoritmo definisce le condizioni di produzione, i metodi di costruzione e verifica del blocco e la durata dell'attesa.

---

## Il ciclo di produzione

```rust
fn produce_block(&self, blockchain: &mut Blockchain) {
    let entries = self.select_mempool_entries_for_block(blockchain.get_mempool());

    let block = self.create_block(
        blockchain.current_index() + 1,
        blockchain.get_current_block().hash,
        entries,
    );

    let Ok(block) = block else {
        error!("Unable to produce block!");
        return;
    };

    if !self.verify_block(&block) {
        error!("Produced block {} is invalid", block.print_hash());
        return;
    }

    blockchain.add_block(block);
}
```

---

## Il thread del consenso

Il ciclo di produzione deve essere ripetuto per tutta la durata del nodo, senza bloccarne le altre attività. La struct `Consensus` lo esegue all'interno di un thread dedicato e ne controlla l'avvio e l'arresto:

```rust
pub struct Consensus {
    thread_handler: Option<JoinHandle<()>>,
    is_running_flag: Arc<AtomicBool>,
}
```

`AtomicBool` è un booleano che può essere letto e modificato da più thread senza l'uso di un `Mutex`. Il thread controlla il suo valore a ogni iterazione e termina quando il valore diventa `false`.

---

## Il thread del consenso

```rust
pub fn start_consensus(
    &mut self,
    consensus_algorithm: impl ConsensusAlgorithm,
    blockchain: Arc<Mutex<Blockchain>>,
) {
    let blockchain_local = Arc::clone(&blockchain);
    let is_running_flag_local = Arc::clone(&self.is_running_flag);

    self.is_running_flag.store(true, Ordering::Release);

    let handler = thread::spawn(move || {
        let mut consensus_algorithm = consensus_algorithm;
        while is_running_flag_local.load(Ordering::Acquire) {
            {
                let mut blockchain = blockchain_local.lock().unwrap();

                consensus_algorithm.step(&mut blockchain);
            }

            consensus_algorithm.wait();
        }
    });

    self.thread_handler = Some(handler);
}
```

---

## Il thread del consenso

Il flag deve essere impostato prima della creazione del thread: in caso contrario, il thread potrebbe leggere il valore `false` e terminare immediatamente.

I parametri `Ordering::Release` e `Ordering::Acquire` garantiscono che il valore scritto da un thread sia visibile al thread che lo legge.

Per arrestare il consenso, il metodo `stop_consensus` imposta il flag a `false` e attende la terminazione del thread attraverso `join`.

---

## Il thread del consenso

Il metodo `step` viene eseguito mentre il thread detiene il lock della blockchain. L'invocazione di `wait` avviene dopo il rilascio del lock:

```rust
{
    let mut blockchain = blockchain_local.lock().unwrap();

    consensus_algorithm.step(&mut blockchain);
}

consensus_algorithm.wait();
```

L'attesa deve essere eseguita all'esterno di `step`, per permettere agli altri thread di accedere alla blockchain durante tale intervallo.

---

## Esercizio

- Aggiungere al trait il metodo `produce_block` e l'implementazione di default di `step`;
- Creare la struct `Consensus`, con i metodi `start_consensus` e `stop_consensus`;
- Scrivere un test che avvii `DummyConsensus` su una blockchain con un blocco di genesi e verifichi che una transazione aggiunta alla mempool venga inclusa in un nuovo blocco.

---

## I limiti dell'algoritmo fittizio

L'algoritmo fittizio realizza tutte le operazioni del consenso, ma non risponde alle domande che un algoritmo reale deve risolvere: non stabilisce quali nodi hanno il diritto di produrre un blocco, né in quale momento.

In una rete composta da più nodi, ciascuno produrrebbe i propri blocchi allo scadere del proprio timer, e i nodi non avrebbero alcun criterio per concordare su un'unica catena.

---

## Questioni aperte

Il nodo dispone di un ciclo di produzione dei blocchi, indipendente dall'algoritmo utilizzato. Restano da affrontare:

- La realizzazione di un programma eseguibile che avvii il nodo;
- Un'identità del nodo che resti la stessa tra un avvio e l'altro;
- Un algoritmo di consenso in cui il diritto di produrre blocchi sia regolato.
