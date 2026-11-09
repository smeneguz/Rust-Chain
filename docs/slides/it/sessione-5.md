---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 5

Crittografia e transazioni

---

## Componenti di una Blockchain

Una blockchain è un sistema composto da diversi componenti chiave, ciascuno con un ruolo unico e specifico. I principali componenti di una blockchain includono:

-   La componente crittografica
-   Le transazioni
-   I blocchi
-   La blockchain stessa
-   I nodi
-   I protocolli di consenso
-   La rete peer-to-peer (P2P)
-   Un server RPC (Remote Procedure Call)

---

## Componenti di una Blockchain

Ciascuno dei componenti elencati svolge un ruolo cruciale nel garantire la sicurezza e non solo è a sua volta composto da sotto-componenti che ne estendono le funzionalità, ma richiede anche alcune scelte progettuali che ne influenzano la possibile compatibilità con altri sistemi blockchain simili.

---

## La componente crittografica

Uno dei mattoni fondamentali di una blockchain è la crittografia, grazie alla quale è possibile garantire sia l'integrità dei dati che l'autenticità delle transazioni.

La componente crittografica di una blockchain si basa su due principali tecniche:

-   Le funzioni hash crittografiche
-   La crittografia a chiave pubblica

---

## La componente crittografica

Le funzioni hash crittografiche sono algoritmi che trasformano un input di qualsiasi dimensione in un output di dimensione fissa, noto come hash. Le caratteristiche principali delle funzioni hash crittografiche includono:

-   **Determinismo**: lo stesso input produce sempre lo stesso output.
-   **Velocità**: l'hash viene calcolato rapidamente.
-   **Resistenza alle collisioni**: è estremamente difficile trovare due input diversi che producano lo stesso output.
-   **Non invertibilità**: dato un hash, è praticamente impossibile risalire all'input originale.
-   **Effetto valanga**: una piccola modifica nell'input produce un cambiamento significativo nell'output.

---

## La componente crittografica

La crittografia a chiave pubblica, nota anche come crittografia asimmetrica, utilizza una coppia di chiavi: una chiave privata e una chiave pubblica, derivata dalla chiave privata attraverso una funzione matematica unidirezionale.

La chiave pubblica può essere condivisa con chiunque, mentre la chiave privata deve essere mantenuta segreta.

---

## La componente crittografica

Grazie alla crittografia a chiave pubblica, è possibile:

-   **Firmare digitalmente** un messaggio con la chiave privata, permettendo a chiunque di verificare l'autenticità del messaggio utilizzando la chiave pubblica;
-   **Crittografare** un messaggio con la chiave pubblica, garantendo che solo il destinatario, in possesso della chiave privata corrispondente, possa decifrarlo.

La firma digitale non equivale a cifrare un messaggio con la chiave privata: è un'operazione distinta, che produce un valore verificabile con la chiave pubblica.

---

## La componente crittografica

In una blockchain, la crittografia viene utilizzata principalmente per:

-   **Autenticare le transazioni**: ogni transazione è firmata digitalmente con la chiave privata del mittente, permettendo a chiunque di verificare la sua autenticità utilizzando la chiave pubblica del mittente;
-   **Verificare l'integrità dei dati**: le funzioni hash crittografiche sono utilizzate per creare un'impronta digitale unica per ogni blocco e transazione, garantendo che qualsiasi modifica ai dati all'interno del blocco sia facilmente rilevabile.
-   **Strutture crittografiche**: strutture dati come Merkle Tree, che utilizzano funzioni hash per garantire l'integrità e la verifica efficiente delle transazioni all'interno di un blocco.

---

## La componente crittografica

La crittografia è anche utilizzata a livello di rete per stabilire connessioni sicure tra i nodi della rete blockchain, garantendo che le comunicazioni siano protette da intercettazioni e manomissioni.

Questo meccanismo è tuttavia _separato_ dalla crittografia utilizzata per le transazioni e i dati all'interno della blockchain, e spesso utilizza protocolli e algoritmi differenti.

---

## La componente crittografica

La scelta delle primitive crittografiche da utilizzare in una blockchain è una decisione cruciale e deve tenere in considerazione diversi fattori, tra cui:

-   **Sicurezza**: la robustezza degli algoritmi crittografici contro attacchi noti e potenziali vulnerabilità future;
-   **Performance**: l'efficienza computazionale degli algoritmi, che può influenzare la velocità di elaborazione delle transazioni e la scalabilità della rete;
-   **Standardizzazione**: l'adozione di algoritmi che sono ampiamente riconosciuti e accettati dalla comunità crittografica;
-   **Longevità**: la previsione della durata della sicurezza degli algoritmi nel tempo, considerando l'evoluzione delle capacità computazionali e delle tecniche di attacco;

---

## La componente crittografica

Gli algoritmi di hashing comunemente utilizzati nelle blockchain includono:

-   **SHA-256**: utilizzato in Bitcoin e molte altre blockchain, noto per la sua sicurezza e robustezza;
-   **Keccak-256**: utilizzato in Ethereum, variante della famiglia SHA-3;

In ambito post-quantum si stanno esplorando nuove funzioni hash resistenti agli attacchi quantistici, come **KangarooTwelve** (K12), che offre una buona combinazione di sicurezza e performance ma è molto giovane e non ancora ampiamente adottata.

---

## La componente crittografica

La scelta dell'algoritmo di hashing crittografico ha un impatto importante, e anche nel caso di nodi che implementano lo stesso protocollo di consenso, l'uso di algoritmi diversi può portare a incompatibilità tra le reti.

È anche importante ricordare che sebbene esistano algoritmi post-quantum, gli algoritmi di hashing comunemente utilizzati oggi, come SHA-256 e Keccak-256 sono considerati ragionevolmente sicuri contro gli attacchi quantistici: gli attacchi noti come l'algoritmo di Grover offrono solo un miglioramento quadratico nella ricerca di pre-immagini, il che significa che la sicurezza di questi algoritmi rimane robusta anche in presenza di computer quantistici.

---

## Il progetto

Il progetto è un workspace Cargo che contiene la libreria `chaincore`, in cui risiede la logica della blockchain:

```bash
cargo new --lib chaincore
```

```toml
[workspace]
resolver = "2"
members = ["chaincore"]
```

Il primo elemento da implementare è la funzione di hash, utilizzata da tutti gli altri componenti.

---

## Un algoritmo di hash intercambiabile

La scelta dell'algoritmo è una decisione progettuale, che può cambiare nel tempo. Il resto del codice deve quindi dipendere da un'interfaccia comune:

```rust
pub trait CryptoHasher {
    type Hasher;
    type Hash: CryptoHash;

    fn init(&mut self);
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Hash;
}
```

Il metodo `update` può essere invocato più volte, e `finalize` restituisce l'hash dei dati ricevuti.

---

## Il risultato dell'hash

Il trait `CryptoHash` descrive il valore prodotto. Il metodo `zero` restituisce un hash convenzionale, utile ad esempio come riferimento del primo blocco:

```rust
pub trait CryptoHash: Sized {
    type Output: AsRef<[u8]> + Into<Vec<u8>>;

    fn zero() -> Self;
    fn as_bytes(&self) -> &[u8];
    fn from_bytes(bytes: &[u8]) -> Option<Self>;
    fn to_bytes(&self) -> Self::Output;
}
```

---

## La scelta dell'algoritmo

Le **feature** di Cargo permettono di selezionare l'algoritmo al momento della compilazione, e un alias rende il tipo risultante disponibile al resto del codice:

```rust
#[cfg(feature = "sha3")]
pub use sha3_hasher::Sha3Hasher as ActiveCryptoHasher;
```

```rust
pub type Hash = <ActiveCryptoHasher as crypto_hasher::CryptoHasher>::Hash;
```

---

## Esercizio

- Creare il workspace e la libreria `chaincore`;
- Definire i trait `CryptoHasher` e `CryptoHash`;
- Implementarli per SHA3-256, utilizzando la libreria `sha3` e dotando il tipo di un costruttore `new`;
- Scrivere un test che verifichi che lo stesso input produca sempre lo stesso hash, e che input diversi producano hash diversi.

---

## Chiavi e firme

Anche l'algoritmo di firma deve poter essere sostituito. Il trait `CryptoBackend` raccoglie le operazioni necessarie, e i tipi associati ne descrivono i dati:

```rust
pub trait CryptoBackend {
    type PublicKey: CryptoKey;
    type PrivateKey: CryptoKey;
    type Signature: CryptoSignature;
    type KeyPair;

    fn get_name() -> String;
    fn generate_keypair() -> Self::KeyPair;
    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature;
    fn verify(
        message: &[u8],
        signature: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> bool;
}
```

---

## Esercizio

- Definire i trait `CryptoBackend`, `CryptoKey` e `CryptoSignature`;
- Implementarli per Ed25519, utilizzando la libreria `ed25519-dalek`;
- Definire gli alias `PublicKey`, `PrivateKey`, `Signature` e `KeyPair`, analogamente a `Hash`;
- Scrivere un test che firmi un messaggio e verifichi la firma, e un test che verifichi il rifiuto di un messaggio diverso da quello firmato.

---

## Le transazioni

In una blockchain, le transazioni rappresentano dei _messaggi_ che vengono inviati tra i nodi della rete per _cambiare lo stato_ del sistema.

Nelle blockchain classiche come Bitcoin, una transazione rappresenta il trasferimento di una certa quantità di criptovaluta da un indirizzo a un altro.

In altre blockchain, come Ethereum, le transazioni possono anche includere operazioni più complesse, come l'esecuzione di funzioni su Smart Contract.

---

## Le transazioni

Una transazione contiene normalmente tre elementi fondamentali: l'indirizzo del **mittente**, l'indirizzo del **destinatario** e una **firma digitale** che garantisce l'autenticità della transazione.

In base al tipo e all'architettura della blockchain una transazione può includere anche altri campi, come ad esempio un nonce, un campo dati, ecc...

---

## Chiavi private, pubbliche e indirizzi

In una blockchain, ogni utente possiede una coppia di chiavi crittografiche: una **chiave privata** e una **chiave pubblica**.

La **chiave privata** è utilizzata per firmare digitalmente le transazioni, garantendo che solo il proprietario della chiave possa autorizzare il trasferimento di fondi o l'esecuzione di operazioni.

La **chiave pubblica** è derivata dalla chiave privata attraverso una funzione matematica unidirezionale ed è utilizzata come identificativo dell'utente all'interno della rete, talvolta sotto forma di **indirizzo**.

Un **indirizzo** è una versione più corta e leggibile della chiave pubblica, derivato attraverso hashing e codifica della stessa.

---

## Modelli di gestione dello stato

Una delle scelte architetturali più importanti in una blockchain riguarda il modello di gestione dello stato e delle transazioni.

I due modelli più comuni sono:

-   Il modello **UTXO** (Unspent Transaction Output);
-   Il modello **Account**.

---

## Modelli di gestione dello stato

Il modello UTXO prevede che ogni transazione sia composta da un certo numero di _input_ ed un certo numero di _output_.

Un _input_ rappresenta un riferimento ad un output di una transazione precedente, mentre un _output_ rappresenta l'importo trasferito ad un certo indirizzo.

In questo modello, lo stato della blockchain è rappresentato dall'insieme degli output non spesi (UTXO), ovvero gli output delle transazioni che non sono stati ancora utilizzati come input in altre transazioni.

Questo modello è utilizzato da Bitcoin, Cardano e da molte altre criptovalute.

---

## Modelli di gestione dello stato

Il modello Account, invece, prevede che ogni utente abbia un _conto_ (account) associato ad un indirizzo, che tiene traccia del saldo e delle transazioni effettuate.

Ogni transazione modifica direttamente il saldo dell'account del mittente e del destinatario, ed è compito dei nodi della rete mantenere aggiornato lo stato degli account.

Questo modello è utilizzato da Ethereum, BNB Smart Chain e da molte altre piattaforme di smart contract.

---

## Modello di gestione dello stato

Entrambi i modelli presentano vantaggi e svantaggi, e la scelta del modello richiede quindi di valutare attentamente i trade-off che ne derivano.

---

## Modello di gestione dello stato

| Caratteristica     | UTXO                                               | Account-Based                               |
| ------------------ | -------------------------------------------------- | ------------------------------------------- |
| **Auditabilità**   | Tracciabilità puntuale                             | Stato più compatto, meno dettagliato        |
| **Parallelismo**   | Transazioni indipendenti e validabili in parallelo | Conflitti se due tx usano lo stesso account |
| **Privacy**        | Possibile frammentare i fondi in più indirizzi     | Tutte le operazioni visibili su un account  |
| **Smart contract** | Difficili da implementare                          | Naturali e flessibili                       |

---

## Le transazioni

Per implementare quindi le transazioni in una blockchain è necessario:

-   Scegliere un modello di gestione dello stato (UTXO o Account-Based);
-   Definire la struttura della transazione, includendo i campi necessari come mittente, destinatario, importo, firma digitale, ecc.;
-   Scegliere le funzioni crittografiche per la firma digitale e la verifica delle transazioni;
-   Implementare la logica di validazione delle transazioni, assicurandosi che rispettino le regole del protocollo;
-   Implementare meccanismi per prevenire la doppia spesa e garantire l'integrità delle transazioni.

---

## Gli output di una transazione

L'implementazione adotta il modello UTXO. Un output indica il destinatario e l'importo:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionOutput {
    pub recipient: PublicKey,
    pub amount: u64,
}
```

---

## Gli input di una transazione

Un input individua l'output da spendere, attraverso l'hash della transazione che lo ha creato e la sua posizione, e riporta la chiave pubblica e la firma di chi lo spende:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionInput {
    pub previous_tx_hash: Hash,
    pub output_index: u32,
    pub signature: Signature,
    pub public_key: PublicKey,
}
```

---

## La firma di un input

```rust
pub fn new(
    tx_hash: Hash,
    output_index: u32,
    public_key: &PublicKey,
    private_key: &PrivateKey,
) -> Self {
    let hash = Self::create_hash(output_index, tx_hash, &public_key);
    let signature = ActiveCryptoBackend::sign(&hash.as_bytes(), &private_key);

    TransactionInput {
        previous_tx_hash: tx_hash,
        output_index,
        public_key: public_key.clone(),
        signature,
    }
}
```

---

## La transazione

Una transazione raccoglie input e output, ed è identificata da un hash calcolato sul suo contenuto. Una transazione priva di input è detta **coinbase**, e crea nuovi importi:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
}

pub fn is_coinbase_tx(&self) -> bool {
    return self.inputs.len() == 0;
}
```

---

## Esercizio

- Definire `TransactionOutput`, `TransactionInput` e `Transaction`;
- Implementare `TransactionInput::new`, il metodo `verify` e `Transaction::new`, che calcola l'hash a partire da input e output;
- Scrivere un test che crei una coinbase e una transazione che ne spende l'output, verificando la firma dell'input.

---

## Questioni aperte

Il progetto dispone di funzioni di hash, firme digitali e transazioni. Restano da affrontare:

- La raccolta delle transazioni in blocchi;
- Il collegamento dei blocchi in una catena;
- La gestione delle transazioni in attesa di essere incluse.
