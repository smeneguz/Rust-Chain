---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 17

Gli attacchi ai blocchi

---

## I blocchi ricevuti

Un blocco viene prodotto da un solo nodo e applicato da tutti gli altri, ed è quindi un bersaglio più interessante di una singola transazione: chi riesce a farlo accettare modifica lo stato di ogni nodo.

Un nodo deve dunque accertare chi ha prodotto il blocco, se ne aveva il diritto e se il suo contenuto rispetta le regole.

Anche in questo caso ogni lacuna viene sfruttata modificando il proprio client, e chiusa da una difesa verificata con un test che riproduce l'attacco.

---

## I blocchi falsificati

Un blocco dichiara il proprio autore e riporta una firma, che nessun nodo controlla al momento della ricezione. Un client può quindi pubblicare un blocco a nome di un'altra chiave:

```rust
let block = Block::new(
    index,
    previous_block_hash,
    transactions,
    BlockMetadata::PoA,
    &victim.public_key,
    &attacker.private_key,
);
```

---

## I blocchi falsificati

La verifica della firma non dipende dallo stato della catena e trova quindi posto nel metodo `is_valid` del blocco:

```rust
fn has_valid_signature(&self) -> bool {
    ActiveCryptoBackend::verify(
        &self.hash.as_bytes(),
        &self.signature,
        &self.author,
    )
}
```

---

## Le regole del consenso

Il metodo `verify_block` si applica ai soli blocchi prodotti dal nodo stesso. Un blocco ricevuto dalla rete non è sottoposto ad alcuna regola di consenso: chiunque può produrre blocchi, anche senza essere un validatore.

Il metodo controlla che l'autore sia un validatore, ma non che sia il suo turno:

```rust
if self.expected_signer(block.index) != Some(public_key) {
    warn!(
        "Block {} was signed by a validator out of turn",
        block.print_hash()
    );
    return false;
}
```

---

## Le regole del consenso

La struct `Blockchain` non conosce l'algoritmo in uso, e il consenso viene eseguito nel proprio thread. L'algoritmo può fornire le proprie regole sotto forma di una chiusura, che la catena applica a ogni blocco:

```rust
pub type BlockVerifier = Box<dyn Fn(&Block) -> bool + Send>;

pub fn set_block_verifier(&mut self, verifier: BlockVerifier) {
    self.block_verifier = Some(verifier);
}
```

Il vincolo `Send` permette di condividere la blockchain tra i thread.

---

## Le regole del consenso

Il metodo `validate_block` applica la chiusura a tutti i blocchi tranne il blocco di genesi, che non è firmato da un validatore:

```rust
if !block.is_genesis_block() && !self.is_accepted_by_verifier(block) {
    return false;
}
```

```rust
fn is_accepted_by_verifier(&self, block: &Block) -> bool {
    match &self.block_verifier {
        Some(verifier) => verifier(block),
        None => true,
    }
}
```

---

## Le regole del consenso

Il comando `run` registra le regole prima di avviare la rete, per sottoporre a verifica anche i blocchi ottenuti con la sincronizzazione:

```rust
let poa = create_proof_of_authority(&genesis.consensus, &key_pair)?;

if let Some(poa) = &poa {
    let rules = poa.clone();

    blockchain
        .lock()
        .unwrap()
        .set_block_verifier(Box::new(move |block| rules.verify_block(block)));
}
```

La struct `ProofOfAuthority` deve implementare `Clone`, dato che il thread del consenso ne utilizza un'istanza.

---

## La coinbase

Nessun nodo controlla l'importo di una coinbase. Un validatore può quindi assegnarsi un importo arbitrario:

```rust
let coinbase = Transaction::coinbase(index, vec![TransactionOutput {
    recipient: signer.public_key.clone(),
    amount: 1_000_000,
}]);
```

La coinbase deve rispettare tre regole: occupare la prima posizione, indicare l'altezza del proprio blocco e non superare le commissioni delle transazioni incluse.

---

## La coinbase

```rust
pub fn check_block_coinbase(&self, block: &Block) -> bool {
    if block.is_genesis_block() {
        return true;
    }

    let position = block.transactions.iter().position(|tx| tx.is_coinbase_tx());

    let Some(position) = position else {
        return true;
    };

    let coinbase = &block.transactions[position];

    if position != 0 || coinbase.coinbase_block_index != Some(block.index) {
        return false;
    }

    // ...
}
```

---

## La coinbase

La somma degli output si confronta infine con le commissioni del blocco:

```rust
match (
    coinbase.get_output_total(),
    self.calculate_block_fees(block),
) {
    (Some(total), Ok(fees)) => total <= fees,
    _ => false,
}
```

Il controllo avviene dopo la verifica dei totali, che garantisce la correttezza del calcolo delle commissioni.

---

## Esercizio

- Pubblicare un blocco a nome di un altro validatore, un blocco fuori turno e un blocco con una coinbase da 1.000.000;
- Implementare la verifica della firma del blocco, il controllo del turno, `set_block_verifier` e `check_block_coinbase`;
- Scrivere un test per ciascuno degli attacchi;
- Ripetere gli attacchi e verificare che i blocchi vengano rifiutati.

---

## I blocchi fuori ordine

Sulla rete i blocchi possono arrivare in un ordine diverso da quello di produzione. Un blocco successivo viene conservato in attesa di quelli mancanti, ma prima è validato rispetto allo stato attuale della catena.

Se il blocco spende un output creato da un blocco non ancora ricevuto, l'output risulta inesistente e il blocco viene scartato, anche se è corretto.

Prima di conservare un blocco è possibile controllare solo ciò che non dipende dalla catena.

---

## I blocchi fuori ordine

Si riorganizza il metodo `add_block` in base a questa distinzione:

```rust
if !block.is_valid() {
    return false;
}

// Conservazione dei blocchi successivi, in attesa dei precedenti

if !self.validate_block(&block) {
    return false;
}
```

Il metodo `validate_block` viene eseguito quando il blocco può essere collegato alla catena, anche per i blocchi conservati in attesa.

---

## Esercizio

- Riorganizzare il metodo `add_block`;
- Scrivere un test in cui il secondo di due blocchi consecutivi, che spende un output creato dal primo, arrivi prima di esso;
- Verificare che al termine la catena contenga entrambi i blocchi.

---

## Il validatore assente

Il turno dipende dalla sola altezza del blocco: se un validatore si disconnette, nessun altro può produrre il blocco che gli spetta, e la catena si ferma.

Il comportamento non deriva da un errore, ma da una scelta tra le due proprietà di un algoritmo di consenso:

- La **safety** è preservata: a ogni altezza corrisponde un solo produttore, e i nodi non possono divergere;
- La **liveness** è sacrificata: l'assenza di un solo validatore arresta la rete.

---

## Il validatore assente

Consentire a un altro validatore di subentrare dopo un certo tempo ripristina la liveness, ma introduce un rischio: un blocco in ritardo e il blocco del sostituto possono occupare la stessa altezza.

Gli algoritmi reali affrontano il problema in modi diversi. In Clique (EIP-225) un validatore può firmare fuori turno con un ritardo casuale, e la scelta tra due catene si basa su un peso assegnato ai blocchi in turno.

---

## Discussione

- Quale tra safety e liveness è preferibile per una rete di pagamenti? E per un sistema di registrazione di eventi?
- Quali regole sarebbero necessarie per consentire a un validatore di subentrare a uno assente?
- Come dovrebbe reagire la rete a un validatore che firma due blocchi diversi alla stessa altezza?

---

## Riepilogo

| Dato        | Verifica                                                      |
| ----------- | ------------------------------------------------------------- |
| Input       | L'output esiste, non è speso, appartiene alla chiave indicata |
| Firma input | Corrisponde alla chiave e copre gli output                    |
| Transazione | Hash ricalcolato, totali corretti e rappresentabili           |
| Blocco      | Hash ricalcolato, firma dell'autore, regole del consenso      |
| Coinbase    | Prima posizione, altezza corretta, entro le commissioni       |

---

## Questioni aperte

La rete di validatori noti rifiuta ora i messaggi che violano le regole. Restano da affrontare:

- L'apertura della rete a partecipanti non noti a priori;
- Il criterio con cui stabilire il diritto di produrre un blocco in assenza di un elenco di validatori;
- La scelta tra catene diverse, che in una rete aperta può presentarsi anche in assenza di attacchi.
