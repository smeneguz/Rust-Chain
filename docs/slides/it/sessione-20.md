---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 20

Gli alberi di Merkle e il client leggero

---

## Un nodo che non può scaricare tutto

Un nodo completo scarica e verifica ogni blocco. Un'applicazione su un telefono, che deve soltanto sapere se un pagamento è stato confermato, non dispone delle risorse per farlo.

Chiedere a un peer se il pagamento esiste non è sufficiente, perché il peer potrebbe mentire. Il client ha bisogno di una **prova** che possa controllare da solo, scaricando pochi dati.

---

## Il limite dell'hash della lista

L'hash di un blocco copre gli hash di tutte le sue transazioni. Per dimostrare che una transazione ne fa parte è quindi necessario inviare l'intera lista, in modo che il client possa ricalcolare il risultato.

| Transazioni nel blocco | Dati da inviare |
| ---------------------- | --------------- |
| 16                     | 512 byte        |
| 1024                   | 32 KB           |

Una dimensione proporzionale al numero di transazioni è proprio ciò che il client vuole evitare.

---

## L'albero di Merkle

Un **albero di Merkle** riduce una lista di hash a uno solo, detto **radice**, calcolando l'hash di coppie di nodi a ogni livello:

```
              radice
             /      \
          H12        H34
         /   \      /   \
        T1   T2    T3   T4
```

Per dimostrare che `T3` appartiene all'albero è sufficiente fornire `T4` e `H12`: chi verifica ricalcola il percorso e confronta il risultato con la radice. Servono circa log₂(n) hash: 10 per un blocco di 1024 transazioni, ovvero 320 byte.

---

## A chi serve l'albero

Un nodo completo può farne a meno: legge tutte le transazioni, e l'hash della lista gli garantisce la stessa integrità.

L'albero offre un'unica capacità che una lista non può offrire: la **prova di inclusione** compatta. Altri vantaggi spesso citati, come evitare di ricalcolare le transazioni a ogni tentativo di mining, si ottengono con qualunque hash di dimensione fissa.

L'albero ha quindi senso in presenza di un client che non scarica i blocchi interi.

---

## Il calcolo della radice

In un livello con un numero dispari di nodi, l'ultimo viene accoppiato con se stesso:

```rust
pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return Hash::zero();
    }

    let mut level = leaves.to_vec();

    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| hash_pair(&pair[0], pair.last().unwrap()))
            .collect();
    }

    level[0]
}
```

---

## Esercizio

- Implementare `hash_pair` e `merkle_root` in `block/merkle.rs`;
- Scrivere i test che verificano che la radice dipenda da ogni foglia e dal loro ordine;
- Calcolare la radice delle liste `[a, b, c]` e `[a, b, c, c]`, e confrontare i risultati;
- Calcolare la radice di `[a, b]`, e la radice della lista che contiene come unico elemento il risultato precedente: cosa si osserva?

---

## Due liste, una radice

Accoppiare l'ultimo nodo con se stesso assegna la stessa radice a `[a, b, c]` e `[a, b, c, c]`. Due blocchi con contenuto diverso avrebbero lo stesso hash.

In Bitcoin il problema è noto come **CVE-2012-2459**: un nodo poteva ricevere la variante con la transazione ripetuta, scartarla perché non valida e rifiutare in seguito la versione corretta, ritenendola già esaminata.

Un nodo privo di compagno deve quindi salire di livello invariato.

---

## Foglie e nodi interni

Senza alcuna distinzione tra i livelli, l'hash di un nodo interno può essere presentato come se fosse una foglia.

Per questo foglie e nodi interni si calcolano con un prefisso diverso:

```rust
const LEAF_PREFIX: u8 = 0;
const NODE_PREFIX: u8 = 1;

fn next_level(level: &[Hash]) -> Vec<Hash> {
    level
        .chunks(2)
        .map(|pair| match pair {
            [left, right] => hash_node(left, right),
            _ => pair[0],
        })
        .collect()
}
```

---

## Esercizio

- Implementare `hash_leaf` e `hash_node`, con il prefisso prima dei dati, e `next_level`, e utilizzarli in `merkle_root`, applicando `hash_leaf` a ogni foglia;
- Scrivere i test che verificano che le liste dell'esercizio precedente abbiano ora radici diverse.

---

## La radice nel blocco

L'hash del blocco copre ora la radice, in luogo della lista delle transazioni:

```rust
hasher.update(&metadata.hash().as_bytes());
hasher.update(&transactions_root.as_bytes());
```

```rust
pub fn compute_transactions_root(transactions: &[Transaction]) -> Hash {
    let hashes: Vec<Hash> = transactions.iter().map(|tx| tx.hash).collect();

    merkle_root(&hashes)
}
```

Il candidato di un miner calcola la radice una sola volta, e ogni tentativo di nonce richiede un lavoro indipendente dal numero di transazioni.

---

## Cambiare le regole

Questa modifica cambia l'hash di ogni blocco. Le catene esistenti e i file `chain.jsonl` non sono più validi, e un nodo aggiornato non può comunicare con uno non aggiornato.

Una modifica delle regole non compatibile con le versioni precedenti, che fa divergere chi non si aggiorna, è detta **hard fork** e richiede l'accordo di tutti i partecipanti.

---

## La prova di inclusione

Una prova elenca, dal basso verso l'alto, il nodo adiacente a quello calcolato e il lato in cui si trova:

```rust
pub struct ProofStep {
    #[serde(with = "hex_hash")]
    pub sibling: Hash,
    pub sibling_is_left: bool,
}

pub struct MerkleProof {
    pub steps: Vec<ProofStep>,
}
```

Il lato è necessario perché l'hash di due nodi dipende dal loro ordine.

---

## La generazione della prova

La posizione del nodo adiacente si ottiene invertendo il bit meno significativo. Un nodo privo di compagno non aggiunge alcun passaggio:

```rust
while level.len() > 1 {
    let sibling_position = position ^ 1;

    if let Some(sibling) = level.get(sibling_position) {
        steps.push(ProofStep {
            sibling: *sibling,
            sibling_is_left: sibling_position < position,
        });
    }

    level = next_level(&level);
    position /= 2;
}
```

---

## La verifica della prova

La verifica ricostruisce il percorso e non richiede alcuna informazione sul resto dell'albero:

```rust
pub fn verify_merkle_proof(
    root: &Hash,
    leaf: &Hash,
    proof: &MerkleProof,
) -> bool {
    let computed = proof.steps.iter().fold(hash_leaf(leaf), |current, step| {
        if step.sibling_is_left {
            hash_node(&step.sibling, &current)
        } else {
            hash_node(&current, &step.sibling)
        }
    });

    computed == *root
}
```

---

## Esercizio

- Modificare l'hash del blocco affinché utilizzi la radice, e conservarla in un campo `transactions_root` del candidato;
- Implementare `merkle_proof` e `verify_merkle_proof`;
- Scrivere un test che verifichi la prova di ogni foglia, per tutte le liste da 1 a 33 elementi;
- Scrivere un test che verifichi il rifiuto di una foglia estranea.

---

## Le intestazioni

Un client leggero conserva i blocchi senza le transazioni, sotto forma di **intestazioni**, di dimensione fissa:

```rust
pub struct BlockHeader {
    pub index: u32,
    pub hash: Hash,
    pub previous_block_hash: Hash,
    pub transactions_root: Hash,
    pub timestamp: u128,
    pub author: PublicKey,
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

Il metodo `is_valid` controlla l'hash, il lavoro dichiarato e la firma, senza bisogno delle transazioni. Per brevità sono omessi gli attributi `serde`.

---

## La verifica di un pagamento

Il client parte dall'hash del blocco di genesi, l'unico dato di cui si fida, e controlla che ogni intestazione sia valida e collegata alla precedente, compresa quella di genesi, che lega la radice al suo hash:

```rust
fn is_linked_chain(genesis_hash: &Hash, headers: &[BlockHeader]) -> bool {
    let Some(genesis) = headers.first() else {
        return false;
    };

    genesis.hash == *genesis_hash
        && genesis.is_valid()
        && headers.windows(2).all(|pair| {
            pair[1].previous_block_hash == pair[0].hash
                && pair[1].index == pair[0].index + 1
                && pair[1].is_valid()
        })
}
```

---

## La verifica di un pagamento

La prova viene infine confrontata con la radice dell'intestazione indicata. Il numero di conferme è la distanza dall'ultimo blocco. `PaymentStatus` prevede anche `NotFound` e `NoPeers`:

```rust
let Some(header) = response.headers.get(inclusion.block_index as usize) else {
    return PaymentStatus::InvalidProof;
};

if !verify_merkle_proof(
    &header.transactions_root,
    transaction_hash,
    &inclusion.proof,
) {
    return PaymentStatus::InvalidProof;
}

PaymentStatus::Confirmed {
    confirmations: response.headers.len() as u32 - 1 - inclusion.block_index,
}
```

---

## La richiesta al peer

Un nuovo protocollo request-response trasporta la richiesta, che indica la transazione, e la risposta, che contiene le intestazioni e la prova.

La console e il consenso utilizzano codice bloccante: il comando `verify` invia la richiesta alla rete attraverso un canale, che il nodo controlla insieme agli annunci, e attende l'esito su un secondo canale:

```rust
pub struct PaymentQuery {
    pub transaction_hash: Hash,
    pub reply: Sender<PaymentStatus>,
}
```

---

## Esercizio

- Definire `BlockHeader` in `block/block_header.rs`, `Block::header` e `Blockchain::get_headers`, che restituisce tutte le intestazioni;
- Implementare `create_payment_proof` e `verify_payment`, con i test che verificano un pagamento, il rifiuto di una prova per un'altra transazione e di una catena con un'intestazione mancante;
- Aggiungere il protocollo `/rustchain/payment-proof/1` e il comando `verify <hash>`, associando le risposte alle richieste con una mappa indicizzata per `OutboundRequestId` e rispondendo `NoPeers` in assenza di peer;
- In Proof of Work, eseguire un trasferimento su un nodo e verificarlo da un nodo con `"mining": false`.

---

## I limiti del client leggero

La prova dimostra che una transazione è inclusa in un blocco di una catena con un certo lavoro, ma il client non può accertare che le transazioni siano valide: si affida al fatto che la maggioranza del lavoro segua le regole.

Un peer può anche nascondere la catena migliore e fornirne una più breve. Un client reale interroga più peer e confronta il lavoro delle catene ricevute.

---

## Esercitazione finale

La rete è composta dai client di tutti i partecipanti, con un file di genesi comune:

- Avviare i nodi in Proof of Work, con difficoltà adeguata al numero di partecipanti;
- Eseguire trasferimenti tra i partecipanti e verificarne l'inclusione con il comando `verify`;
- Arrestare e riavviare alcuni nodi durante l'attività;
- Dividere la rete in due gruppi, lasciarli lavorare separatamente e ricollegarli;
- Ripetere gli attacchi già studiati e registrare quali vengono respinti da ciascun client.

---

## Questioni aperte

La blockchain costruita è completa nei meccanismi di base. Restano fuori dal percorso:

- La Proof of Stake e gli altri algoritmi di consenso;
- Il modello ad account e gli smart contract;
- La scoperta automatica dei peer sulla rete;
- Un client leggero che interroghi più peer e conservi le intestazioni.

---

## Il percorso svolto

| Tema        | Risultato                                              |
| ----------- | ------------------------------------------------------ |
| Struttura   | Blocchi, transazioni, output non spesi, mempool        |
| Consenso    | Fittizio, PoA, PoW e scelta della catena               |
| Nodo        | Identità, genesi, console, persistenza                 |
| Rete        | Propagazione e sincronizzazione con libp2p             |
| Sicurezza   | Verifica di transazioni, blocchi e regole del consenso |
| Client      | Alberi di Merkle e verifica dei pagamenti              |
