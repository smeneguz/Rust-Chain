---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 10

La genesi e la Proof of Authority

---

## Il blocco di genesi

Ogni blocco si collega al precedente attraverso il suo hash, ad eccezione del primo. Il **blocco di genesi** è il punto di partenza della catena, e non ha un blocco precedente.

Due nodi con blocchi di genesi diversi costruiscono catene incompatibili, anche se applicano le stesse regole. Il blocco di genesi deve quindi essere identico su tutti i nodi.

---

## Una genesi deterministica

Il metodo `Block::new` acquisisce il timestamp corrente, e l'hash del blocco dipende dal timestamp e dall'autore. Due nodi che creano il blocco in momenti diversi otterrebbero quindi due hash diversi.

Per ottenere lo stesso blocco su tutti i nodi, ogni dato che concorre all'hash deve provenire da una fonte comune: un file di genesi distribuito a tutti i nodi prima dell'avvio.

---

## Il file di genesi

```json
{
	"consensus": {
		"engine": "dummy",
		"config": { "wait": 500 }
	},
	"timestamp": 0,
	"genesis_identity": {
		"public": "1f0a9c3e...",
		"private": "77b2e410..."
	},
	"coinbase": [
		{ "address": "8693115e...", "amount": 1000 }
	]
}
```

---

## Il file di genesi

- `consensus` stabilisce l'algoritmo, che deve essere lo stesso per tutti i nodi;
- `timestamp` sostituisce l'orario corrente, rendendo l'hash indipendente dal momento dell'avvio;
- `genesis_identity` è una coppia di chiavi dedicata al solo blocco di genesi: l'hash dipende dall'autore, che deve quindi essere comune a tutti i nodi. La chiave è pubblicata nel file e non conferisce alcun diritto sui blocchi successivi;
- `coinbase` assegna gli importi iniziali, senza i quali nessun indirizzo disporrebbe di fondi da spendere.

---

## La generazione del file di genesi

Il comando `create-config` genera anche il file di genesi. La coppia di chiavi dedicata al blocco di genesi è distinta da quella del nodo, mentre la prima assegnazione iniziale viene destinata al nodo stesso, in modo che disponga di fondi:

```rust
pub fn with_genesis_identity(template: &str, key_pair: &KeyPair) -> String {
    let mut genesis: Value = serde_json::from_str(template).expect("Invalid genesis template");

    genesis["genesis_identity"] = identity_json(&ActiveCryptoBackend::generate_keypair());
    genesis["coinbase"][0]["address"] = json!(hex::encode(key_pair.public_key.to_bytes()));

    serde_json::to_string_pretty(&genesis).expect("Unable to serialize the genesis file")
}
```

Per avviare più nodi sulla stessa catena, il file generato per uno di essi deve essere copiato in tutti gli altri.

---

## La lettura del file di genesi

La sezione `consensus` contiene campi diversi per ogni algoritmo. Gli attributi di `serde` permettono di rappresentarla con un enum, in cui il campo `engine` seleziona la variante e il campo `config` ne contiene i dati:

```rust
#[derive(Deserialize)]
#[serde(tag = "engine", content = "config", rename_all = "lowercase")]
pub enum ConsensusSettings {
    Dummy { wait: u64 },
}
```

---

## La lettura del file di genesi

La struct `Genesis` rispecchia la struttura del file:

```rust
#[derive(Deserialize)]
pub struct Genesis {
    pub consensus: ConsensusSettings,
    pub timestamp: u128,
    pub genesis_identity: NodeIdentity,
    pub coinbase: Vec<GenesisAllocation>,
}
```

---

## La creazione del blocco

Il metodo `Block::genesis` riceve il timestamp come parametro, e fissa l'altezza e l'hash del blocco precedente.

Le assegnazioni iniziali vengono registrate con una transazione **coinbase**, ovvero una transazione priva di input che crea nuovi importi. Un blocco può contenerne una sola, per cui ogni assegnazione del file diventa un output della stessa transazione.

---

## La creazione del blocco

```rust
pub fn genesis(
    transactions: Vec<Transaction>,
    timestamp: u128,
    author: &PublicKey,
    private_key: &PrivateKey,
) -> Self {
    Self::with_timestamp(
        0,
        Hash::zero(),
        transactions,
        timestamp,
        BlockMetadata::None,
        author,
        private_key,
    )
}
```

---

## La creazione del blocco

```rust
pub fn block(&self) -> Result<Block, Box<dyn Error>> {
    let mut outputs = Vec::new();

    for allocation in &self.coinbase {
        outputs.push(TransactionOutput {
            recipient: parse_public_key(&allocation.address)?,
            amount: allocation.amount,
        });
    }

    let key_pair = self.genesis_identity.key_pair()?;

    Ok(Block::genesis(
        vec![Transaction::new(vec![], outputs)],
        self.timestamp,
        &key_pair.public_key,
        &key_pair.private_key,
    ))
}
```

---

## Esercizio

- Far generare il file di genesi al comando `create-config`;
- Implementare `Block::genesis` e la struct `Genesis`, con il metodo `block`;
- Scrivere un test che costruisca due volte il blocco a partire dallo stesso file, a una certa distanza di tempo, e verifichi che i due hash coincidano.

---

## L'avvio del nodo

Il comando `run` riunisce tutti i componenti del nodo:

1. Legge i file `config.json` e `genesis.json`;
2. Ricostruisce l'identità del nodo;
3. Crea la catena a partire dal blocco di genesi;
4. Avvia l'algoritmo di consenso indicato nel file di genesi.

---

## L'avvio del nodo

```rust
let directory = Path::new(&args.directory);

let config = Config::from_file(directory.join("config.json").to_str().unwrap())?;
let genesis = Genesis::from_file(directory.join("genesis.json").to_str().unwrap())?;

let key_pair = config.node_identity.key_pair()?;
let blockchain = Arc::new(Mutex::new(Blockchain::from_genesis(
    &args.directory,
    genesis.block()?,
)));
```

La blockchain è racchiusa in `Arc<Mutex<...>>` perché viene condivisa con il thread del consenso.

---

## L'avvio del nodo

```rust
let mut consensus = Consensus::new();

match genesis.consensus {
    ConsensusSettings::Dummy { wait } => consensus.start_consensus(
        DummyConsensus::new(key_pair, Duration::from_millis(wait)),
        blockchain,
    ),
}

loop {
    thread::park();
}
```

Il consenso viene eseguito in un thread dedicato. Il ciclo finale mantiene attivo il thread principale, in modo che il processo non termini.

---

## L'esecuzione

```bash
cargo run -- create-config nodo-1
RUST_LOG=info cargo run -- run nodo-1
```

La variabile `RUST_LOG` stabilisce il livello di dettaglio dei log. Con il valore `info` è possibile osservare l'aggiunta dei blocchi alla catena.

---

## Esercizio

- Implementare il comando `run`;
- Creare la configurazione di un nodo e avviarlo, verificando che i blocchi vengano prodotti alla cadenza indicata nel file di genesi;
- Riavviare il nodo e verificare che l'autore dei blocchi non sia cambiato.

---

## Un algoritmo reale

Il primo algoritmo reale da implementare è la **Proof of Authority**, in cui i nodi autorizzati a produrre blocchi sono noti a priori. Questo permette di lavorare sulle regole del consenso senza introdurre il mining.

La struttura del consenso resta invariata: la Proof of Authority è un'altra implementazione del trait `ConsensusAlgorithm`.

---

## Proof of Authority

Nella **Proof of Authority** il diritto di produrre blocchi appartiene a un insieme di **validatori** noti, identificati dalla propria chiave pubblica.

La partecipazione è limitata alle identità riconosciute dalla rete. Un validatore che viola le regole può essere identificato e rimosso dall'insieme dei validatori autorizzati.

---

## Proof of Authority

È un modello adatto a contesti in cui i partecipanti si conoscono, come reti private, consorzi o reti di test. Clique (EIP-225) e Aura sono due esempi di algoritmi PoA utilizzati in ambito Ethereum.

Questo modello comporta una forte centralizzazione, ma permette di produrre blocchi a cadenza regolare senza il costo computazionale del mining.

---

## Configurazione dei validatori

L'implementazione della Proof of Authority richiede di definire:

- L'insieme dei validatori autorizzati, che deve essere uguale su tutti i nodi;
- Il criterio di assegnazione del turno di produzione;
- L'intervallo di tempo tra i blocchi.

Ogni nodo deve poter determinare il validatore atteso e il momento di produzione a partire dalle stesse regole e dagli stessi dati.

---

## Il determinismo

Un calcolo su cui più nodi devono concordare deve essere **deterministico**: a parità di dati in ingresso, deve produrre lo stesso risultato su qualunque macchina.

Una prima rappresentazione possibile dell'insieme dei validatori è un `HashSet`, che impedisce i duplicati e consente una ricerca efficiente:

```rust
pub struct ProofOfAuthority {
    authorized_signers: HashSet<PublicKey>,
}
```

L'assegnazione dei turni richiede che tutti i nodi utilizzino lo stesso ordine dei validatori.

---

## Il determinismo

```rust
use std::collections::HashSet;

fn main() {
    let mut validators = HashSet::new();

    validators.insert("alice");
    validators.insert("bob");
    validators.insert("carol");

    for validator in &validators {
        println!("{validator}");
    }
}
```

L'ordine di stampa può cambiare tra un'esecuzione e l'altra: in Rust le `HashMap` e gli `HashSet` utilizzano un seme casuale, scelto per proteggersi da attacchi basati sulle collisioni.

---

## Esercizio

Eseguire il programma precedente più volte e osservare l'output.

Se due nodi assegnassero i turni scorrendo il proprio `HashSet`, cosa accadrebbe?

---

## Un insieme ordinato

Una soluzione è mantenere i validatori in un vettore **ordinato in base ai byte della chiave pubblica**.

L'ordinamento permette a due nodi con lo stesso insieme di validatori di ottenere lo stesso elenco, indipendentemente dall'ordine di inserimento.

```rust
pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
}
```

---

## Un insieme ordinato

Per cercare un validatore all'interno del vettore ordinato è possibile utilizzare la ricerca binaria. Se il validatore non è presente, il metodo restituisce la posizione in cui inserirlo mantenendo l'ordinamento:

```rust
fn find_signer(&self, signer: &PublicKey) -> Result<usize, usize> {
    self.authorized_signers
        .binary_search_by_key(&signer.to_bytes(), |s| s.to_bytes())
}

pub fn add_signer(&mut self, signer: &PublicKey) -> bool {
    match self.find_signer(signer) {
        Ok(_) => false,
        Err(position) => {
            self.authorized_signers.insert(position, signer.clone());
            true
        }
    }
}
```

---

## Esercizio

- Definire la struct `ProofOfAuthority` con il vettore ordinato di validatori e implementare `add_signer`, `remove_signer`, `is_signer_valid` e `signers`, che restituisce i validatori come slice;
- Scrivere un test che aggiunga gli stessi validatori in ordine diverso a due istanze e verifichi che `signers` restituisca lo stesso risultato.

---

## Assegnazione dei turni

L'assegnazione dei turni può seguire uno schema **round robin**, in cui i validatori si alternano ciclicamente. L'indice del validatore atteso si ottiene calcolando il resto della divisione tra l'altezza del blocco e il numero di validatori:

```rust
pub fn expected_signer(&self, block_index: u32) -> Option<&PublicKey> {
    if self.authorized_signers.is_empty() {
        return None;
    }

    let position = block_index as usize % self.authorized_signers.len();

    self.authorized_signers.get(position)
}
```

---

## Assegnazione dei turni

`expected_signer` è una **funzione pura**: dipende solo dall'altezza e dall'insieme dei validatori.

Il calcolo del validatore atteso non richiede comunicazioni tra i nodi o sincronizzazione degli orologi. La logica può quindi essere verificata attraverso un test, senza avviare thread o connessioni di rete.

---

## Esercizio

Implementare `expected_signer` e scrivere i test che verificano:

- Che in assenza di validatori il risultato sia `None`;
- Che con tre validatori i turni si ripetano ciclicamente in base all'altezza.

---

## La costruzione del blocco

La struct viene completata con la coppia di chiavi del nodo locale, assente se il nodo non è un validatore, e con l'intervallo di tempo tra i blocchi:

```rust
pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
    signer: Option<KeyPair>,
    block_time: Duration,
}
```

Il metodo `create_block` costruisce il blocco con la chiave del validatore locale, e restituisce un errore se il nodo non dispone di tale chiave.

---

## La costruzione del blocco

```rust
fn create_block(
    &self,
    index: u32,
    previous_block_hash: Hash,
    mempool_entries: Vec<MempoolEntry>,
) -> Result<Block, ProofOfAuthorityError> {
    let Some(signer) = &self.signer else {
        return Err(ProofOfAuthorityError::MissingSigner);
    };

    let transactions = mempool_entries.into_iter().map(|entry| entry.tx).collect();

    Ok(Block::new(
        index,
        previous_block_hash,
        transactions,
        BlockMetadata::PoA,
        &signer.public_key,
        &signer.private_key,
    ))
}
```

---

## La verifica del blocco

Il metodo `verify_block` controlla che l'autore del blocco appartenga all'insieme dei validatori e che la firma corrisponda alla sua chiave pubblica:

```rust
fn verify_block(&self, block: &Block) -> bool {
    let public_key = &block.author;

    if !self.is_signer_valid(public_key) {
        warn!(
            "Block {} was signed by an invalid author",
            block.print_hash()
        );
        return false;
    }

    ActiveCryptoBackend::verify(&block.hash.as_bytes(), &block.signature, &public_key)
}
```

---

## Intervallo tra i blocchi

La regola di assegnazione dei turni permette a ciascun validatore di produrre un blocco appena ricevuto quello precedente, senza imporre un intervallo di attesa.

Per limitare la frequenza di produzione si definisce un **block time**, ovvero l'intervallo minimo tra due blocchi consecutivi.

---

## Intervallo tra i blocchi

Se ogni nodo misurasse il tempo dal proprio ultimo blocco prodotto, ciascuno avrebbe un riferimento diverso.

I nodi possono usare come riferimento comune il **timestamp dell'ultimo blocco** della catena. Da quel momento deve trascorrere almeno un block time prima di produrre il successivo.

```rust
fn has_block_time_elapsed(&self, last_block_timestamp: u128) -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    now.saturating_sub(last_block_timestamp) >= self.block_time.as_millis()
}
```

---

## Blocchi vuoti

Quando la mempool è vuota, è possibile scegliere tra due comportamenti:

- Saltare la produzione del blocco consente di risparmiare spazio, ma interrompe l'avanzamento dell'altezza. In questo caso la catena non permette di osservare se i validatori sono ancora attivi;
- Produrre un blocco vuoto occupa spazio, ma permette alla catena di avanzare e al turno di passare al validatore successivo.

L'implementazione utilizzerà la seconda opzione, dato che la produzione di un blocco PoA non richiede mining.

---

## La produzione del blocco

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
    let Some(signer) = &self.signer else {
        return false;
    };

    if !blockchain.is_initialized() {
        return false;
    }

    if self.expected_signer(blockchain.current_index() + 1) != Some(&signer.public_key) {
        return false;
    }

    self.has_block_time_elapsed(blockchain.get_current_block().timestamp)
}
```

---

## L'attesa

Il thread del consenso deve prevedere un'attesa tra due verifiche consecutive delle condizioni di produzione. Un'attesa pari al block time potrebbe ritardare la produzione di un intero intervallo, se la verifica avvenisse appena prima della scadenza.

Per ridurre questo ritardo, l'attesa è una frazione del block time:

```rust
const POLLS_PER_BLOCK_TIME: u32 = 10;

fn wait(&mut self) {
    sleep(self.block_time / POLLS_PER_BLOCK_TIME);
}
```

---

## Esercizio

- Aggiungere i campi `signer` e `block_time`, quest'ultimo con il relativo parametro in `ProofOfAuthority::new`, e implementare `set_signer`, che imposta la chiave locale solo se autorizzata, `create_block`, `verify_block`, `should_produce_block` e `wait`;
- Scrivere un test che avvii due `Consensus` con due validatori diversi sulla **stessa** blockchain, condivisa con `Arc<Mutex<Blockchain>>`, e verifichi che ogni blocco sia firmato dal validatore atteso.

---

## I validatori nella genesi

L'insieme dei validatori deve essere uguale su tutti i nodi e noto prima dell'avvio della catena. Il file di genesi, identico per tutti i nodi, è il punto in cui definirlo:

```json
{
	"consensus": {
		"engine": "poa",
		"config": {
			"block_time": 5000,
			"validators": [
				"8693115e088ddb7c82de4d0f450d306e3197be5e3465dd2d11a3ce333f354efe"
			]
		}
	}
}
```

---

## L'avvio di un validatore

Il nodo registra i validatori letti dalla genesi e imposta come firmatario la propria identità. Un nodo assente dall'elenco viene avviato senza produrre blocchi:

```rust
ConsensusSettings::Poa {
    block_time,
    validators,
} => {
    let mut poa = ProofOfAuthority::new(Duration::from_millis(block_time));

    for validator in &validators {
        poa.add_signer(&parse_public_key(validator)?);
    }

    poa.set_signer(&key_pair);

    consensus.start_consensus(poa, blockchain);
}
```

---

## Esercizio

- Aggiungere a `ConsensusSettings` la variante `Poa`, con i campi `block_time` e `validators`, e gestirla nel comando `run`;
- Inserire la chiave pubblica del nodo nell'elenco dei validatori, avviare il nodo e osservare la produzione dei blocchi;
- Rimuovere la chiave dall'elenco, avviare nuovamente il nodo e verificare che non produca blocchi.

---

## Questioni aperte

L'implementazione permette ai validatori di alternarsi nella produzione dei blocchi. Restano da affrontare:

- La verifica del rispetto dei turni nei blocchi prodotti;
- La remunerazione dei validatori per il lavoro svolto e i criteri con cui assegnarla.
