---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 18

La Proof of Work

---

## Una rete aperta

Nella Proof of Authority il diritto di produrre blocchi deriva da un elenco di validatori noti. In una rete aperta un elenco di questo tipo non esiste, e chiunque può partecipare creando un numero arbitrario di identità.

Il diritto di produrre un blocco deve quindi dipendere da una risorsa che non si possa moltiplicare a piacere.

Nella **Proof of Work** tale risorsa è la potenza di calcolo: per produrre un blocco è necessario dimostrare di aver svolto una certa quantità di lavoro.

---

## Il puzzle

L'hash di un dato non può essere previsto, e l'unico modo per ottenerne uno con una determinata caratteristica è provare valori diversi.

Il **miner** modifica un numero contenuto nel blocco, detto **nonce**, finché l'hash del blocco non inizia con un certo numero di bit a zero, detto **difficoltà**.

| Difficoltà | Tentativi attesi |
| ---------- | ---------------- |
| 8          | 256              |
| 16         | 65.536           |
| 24         | 16.777.216       |

Ogni bit aggiuntivo raddoppia il lavoro atteso, mentre la verifica richiede sempre un solo hash.

---

## I metadati del blocco

Difficoltà e nonce sono registrati nei metadati, che contribuiscono all'hash del blocco. La prova resta così legata al blocco per cui è stata calcolata:

```rust
pub enum BlockMetadata {
    None,
    PoA,
    PoW { difficulty: u32, nonce: u64 },
}
```

```rust
BlockMetadata::PoW { difficulty, nonce } => {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(&difficulty.to_le_bytes());
    hasher.update(&nonce.to_le_bytes());

    hasher.finalize()
}
```

---

## Il conteggio dei bit

Il metodo `leading_zeros` restituisce il numero di bit a zero iniziali di un byte. Il conteggio prosegue finché non si incontra un byte diverso da zero:

```rust
pub fn leading_zero_bits(bytes: &[u8]) -> u32 {
    let mut total = 0;

    for byte in bytes {
        total += byte.leading_zeros();

        if *byte != 0 {
            break;
        }
    }

    total
}
```

---

## Il blocco candidato

La firma di un blocco è molto più costosa del calcolo di un hash e dipende dall'hash finale. Il mining opera quindi su un **candidato**, che contiene i dati del blocco ma non la firma:

```rust
struct Candidate {
    index: u32,
    previous_block_hash: Hash,
    transactions: Vec<Transaction>,
    timestamp: u128,
    difficulty: u32,
    nonce: u64,
}
```

La firma si appone una sola volta, dopo aver trovato il nonce.

---

## La ricerca del nonce

```rust
fn search(&mut self, author: &PublicKey, attempts: u64) -> bool {
    for _ in 0..attempts {
        let hash = Block::create_hash(
            self.index,
            self.previous_block_hash,
            &self.transactions,
            self.timestamp,
            author,
            &self.metadata(),
        );

        if leading_zero_bits(hash.as_bytes()) >= self.difficulty {
            return true;
        }

        self.nonce = self.nonce.wrapping_add(1);
    }

    false
}
```

---

## La verifica

Trovare il nonce richiede molti tentativi, mentre chiunque può controllarlo immediatamente:

```rust
fn verify_block(&self, block: &Block) -> bool {
    let BlockMetadata::PoW { difficulty, .. } = block.metadata else {
        return false;
    };

    block.is_valid() && leading_zero_bits(block.hash.as_bytes()) >= difficulty
}
```

Il metodo `is_valid` ricalcola l'hash del blocco e impedisce quindi di dichiarare un hash che non corrisponde al contenuto.

---

## Esercizio

- Aggiungere la variante `PoW` a `BlockMetadata` e implementare `leading_zero_bits`;
- Definire `Candidate`, con i metodi `metadata`, `search` e `into_block`, rendendo `Block::create_hash` e `Block::with_timestamp` visibili nel pacchetto con `pub(crate)`;
- Implementare `ConsensusAlgorithm` per una nuova struct `ProofOfWork`, in `consensus/proof_of_work.rs`, il cui `create_block` cerca il nonce fino a trovarlo;
- Scrivere i test che verificano un blocco minato a difficoltà 8 e il rifiuto di un blocco privo del lavoro dichiarato.

---

## Il mining e la catena

Il thread del consenso mantiene l'accesso esclusivo alla blockchain per tutta la durata di `step`. Se la ricerca del nonce avvenisse in un'unica operazione, durante il mining:

- La console non potrebbe leggere i saldi;
- La rete non potrebbe aggiungere transazioni e blocchi;
- Il miner continuerebbe a lavorare su un blocco ormai superato, anche dopo aver ricevuto un blocco alla stessa altezza.

---

## Il mining a passi

La ricerca è suddivisa in passi brevi. A ogni `step` il miner prova un numero limitato di nonce e conserva il candidato, rilasciando poi l'accesso alla catena:

```rust
const ATTEMPTS_PER_STEP: u64 = 1_000;
```

```rust
pub struct ProofOfWork {
    author: KeyPair,
    settings: ProofOfWorkSettings,
    difficulty: u32,
    candidate: Option<Candidate>,
}
```

Il valore determina il tempo massimo per cui gli altri thread attendono la catena. Il metodo `wait` deve contenere una pausa di 1 millisecondo: senza di essa il thread riacquisirebbe subito la catena, e console e rete non riuscirebbero ad accedervi.

---

## Il mining a passi

Il candidato è conservato solo se è ancora collegato all'ultimo blocco della catena. In caso contrario viene sostituito:

```rust
let tip = blockchain.get_current_block().hash;

let mut candidate = match self.candidate.take() {
    Some(candidate) if candidate.previous_block_hash == tip => candidate,
    _ => {
        let entries = self
            .select_mempool_entries_for_block(blockchain.get_mempool());

        self.build_candidate(blockchain.current_index() + 1, tip, entries)
    }
};
```

---

## Il mining a passi

Se il nonce non è stato trovato, il candidato viene conservato per il passo successivo. Altrimenti il blocco viene firmato e aggiunto alla catena:

```rust
if !candidate.search(&self.author.public_key, ATTEMPTS_PER_STEP) {
    self.candidate = Some(candidate);
    return;
}

let block = candidate.into_block(&self.author);

if self.verify_block(&block) {
    blockchain.add_block(block);
}
```

---

## Esercizio

- Implementare `step` per `ProofOfWork`, conservando il candidato tra un passo e l'altro;
- Scrivere un test in cui un singolo passo a difficoltà elevata non produca alcun blocco e conservi il candidato;
- Scrivere un test in cui il candidato venga sostituito quando la catena avanza.

---

## La ricompensa

Il mining ha un costo reale in energia e hardware, e la produzione dei blocchi deve essere remunerata per attrarre partecipanti.

A differenza della Proof of Authority, il miner riceve quindi una **ricompensa** fissa, che crea nuovi fondi, oltre alle commissioni delle transazioni incluse.

In Bitcoin la ricompensa si dimezza ogni 210.000 blocchi, e la quantità totale di fondi ha di conseguenza un limite massimo.

---

## La ricompensa

Il candidato contiene una coinbase che paga al miner la ricompensa e le commissioni:

```rust
let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
let mut transactions = vec![Transaction::coinbase(
    index,
    vec![TransactionOutput {
        recipient: self.author.public_key.clone(),
        amount: self.settings.block_reward + fees,
    }],
)];

transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));
```

---

## Il limite della coinbase

I nodi rifiutano una coinbase che supera le commissioni del blocco. La regola deve includere la ricompensa, che ogni nodo conosce dal file di genesi:

```rust
pub fn set_block_reward(&mut self, block_reward: u64) {
    self.block_reward = block_reward;
}
```

```rust
match (
    coinbase.get_output_total(),
    self.calculate_block_fees(block),
) {
    (Some(total), Ok(fees)) => fees
        .checked_add(self.block_reward)
        .is_some_and(|limit| total <= limit),
    _ => false,
}
```

---

## Esercizio

- Definire `ProofOfWorkSettings`, con i campi `initial_difficulty`, `block_reward`, `target_block_time` e `adjustment_interval`, e aggiungere la coinbase a `build_candidate`;
- Implementare `set_block_reward` e aggiornare il limite della coinbase;
- Scrivere un test che verifichi il saldo del miner dopo un blocco contenente un trasferimento;
- Scrivere un test che verifichi il rifiuto di una coinbase superiore a ricompensa e commissioni.

---

## La scelta del consenso

Il file di genesi seleziona la Proof of Work e ne definisce i parametri, che devono essere uguali su tutti i nodi:

```json
{
	"consensus": {
		"engine": "pow",
		"config": {
			"difficulty": 16,
			"reward": 50,
			"block_time": 5000,
			"adjustment_interval": 10
		}
	}
}
```

---

## I nodi che non minano

Non tutti i nodi devono partecipare al mining: un nodo può limitarsi a verificare e diffondere i blocchi. La scelta è locale e si effettua nel file `config.json`, in cui il campo è facoltativo e vale `true` in sua assenza:

```json
{
	"mining": false
}
```

Il comando `run` registra in ogni caso le regole e la ricompensa, perché anche un nodo che non mina deve verificare i blocchi che riceve.

---

## La regolazione della difficoltà

La potenza di calcolo della rete varia nel tempo. A difficoltà costante, un aumento dei miner ridurrebbe l'intervallo tra i blocchi, e una loro riduzione lo allungherebbe.

La difficoltà deve quindi adattarsi all'andamento della rete, secondo una regola che ogni nodo possa applicare a partire dalla sola catena.

In Bitcoin la difficoltà si ricalcola ogni 2016 blocchi, per mantenere un intervallo medio di 10 minuti.

---

## La regolazione della difficoltà

La difficoltà è espressa in bit, e ogni bit raddoppia il lavoro. La regola aggiunge o toglie quindi un bit, se il tempo impiegato differisce dall'obiettivo di oltre un fattore due:

```rust
pub fn adjust_difficulty(current: u32, elapsed_ms: u128, target_ms: u128) -> u32 {
    if elapsed_ms < target_ms / 2 {
        current + 1
    } else if elapsed_ms > target_ms * 2 {
        current.saturating_sub(1).max(1)
    } else {
        current
    }
}
```

---

## La difficoltà attesa

Fra un ricalcolo e l'altro la difficoltà resta quella del blocco precedente:

```rust
let Ok(previous) = blockchain.get_block_with_index(index - 1) else {
    return self.settings.initial_difficulty;
};

let BlockMetadata::PoW { difficulty, .. } = previous.metadata else {
    return self.settings.initial_difficulty;
};

let interval = self.settings.adjustment_interval;

if index <= interval || index % interval != 0 {
    return difficulty;
}
```

---

## La difficoltà attesa

Il primo intervallo viene ignorato, perché verrebbe misurato a partire dal timestamp del blocco di genesi. Negli altri, il tempo impiegato si misura tra il primo e l'ultimo blocco:

```rust
let Ok(first) = blockchain.get_block_with_index(index - interval) else {
    return difficulty;
};

adjust_difficulty(
    difficulty,
    previous.timestamp.saturating_sub(first.timestamp),
    self.settings.target_block_time.as_millis() * (interval - 1) as u128,
)
```

Un intervallo di `n` blocchi comprende `n - 1` attese, da cui deriva il moltiplicatore applicato al tempo obiettivo.

---

## La verifica rispetto alla catena

La difficoltà dichiarata da un blocco va confrontata con quella attesa, altrimenti un miner potrebbe dichiarare un obiettivo più facile. Il controllo richiede l'accesso alla catena, perciò il trait prevede un nuovo metodo:

```rust
fn verify_block_in_chain(&self, _blockchain: &Blockchain, block: &Block) -> bool {
    self.verify_block(block)
}
```

L'implementazione predefinita mantiene il comportamento degli altri algoritmi. Anche la chiusura registrata nella catena riceve ora la blockchain:

```rust
pub type BlockVerifier = Box<dyn Fn(&Blockchain, &Block) -> bool + Send>;
```

---

## La verifica rispetto alla catena

La regolazione si basa sui timestamp, che sono dichiarati dai miner. Un timestamp inventato potrebbe ridurre la difficoltà, perciò deve rispettare due limiti:

```rust
fn verify_block_in_chain(&self, blockchain: &Blockchain, block: &Block) -> bool {
    let BlockMetadata::PoW { difficulty, .. } = block.metadata else {
        return false;
    };

    let Ok(previous) = blockchain.get_block_with_index(block.index - 1) else {
        return false;
    };

    self.verify_block(block)
        && difficulty == self.expected_difficulty(blockchain, block.index)
        && block.timestamp >= previous.timestamp
        && block.timestamp <= now_ms() + MAX_FUTURE_DRIFT_MS
}
```

---

## Esercizio

- Aggiungere la variante `Pow` a `ConsensusSettings` e il campo `mining` alla configurazione, e gestirli nel comando `run`;
- Implementare `adjust_difficulty`, `expected_difficulty` e `verify_block_in_chain`, con `MAX_FUTURE_DRIFT_MS` di 60 secondi, e utilizzare la difficoltà attesa in `step`, prima di costruire un nuovo candidato, registrando con `info!` ogni variazione.

---

## Esercizio

- Scrivere i test che verificano la regolazione della difficoltà, il rifiuto di una difficoltà errata e il rifiuto di un timestamp troppo lontano nel futuro;
- Avviare un miner con difficoltà 10 e block time di 500 ms, e un secondo nodo con `"mining": false`;
- Osservare l'aumento della difficoltà con `RUST_LOG=info` e confrontare i saldi sui due nodi.

---

## Esercizio

Abilitare il mining su entrambi i nodi, a difficoltà bassa, e lasciarli in esecuzione per alcuni secondi.

Confrontare gli hash dei blocchi alla stessa altezza e i saldi dei due nodi: cosa si osserva?

---

## Due miner

Nella Proof of Work nessuna regola stabilisce chi debba produrre il blocco successivo, e due miner possono trovare un nonce valido quasi nello stesso momento.

Entrambi i blocchi sono corretti, ma occupano la stessa altezza. Ciascun nodo conserva quello ricevuto per primo e rifiuta i blocchi costruiti sull'altro.

I nodi proseguono così su catene diverse, senza alcun modo per tornare in accordo.

---

## Questioni aperte

La rete è in grado di produrre e verificare blocchi senza un elenco di validatori. Restano da affrontare:

- La scelta tra catene diverse, in base al lavoro complessivo;
- Il ripristino dello stato quando un nodo passa da una catena a un'altra.
