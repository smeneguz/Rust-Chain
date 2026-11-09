---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 19

I fork e la scelta della catena

---

## Le biforcazioni

Due miner possono trovare un blocco valido alla stessa altezza prima di ricevere quello dell'altro. Nessuno dei due ha commesso errori, ma la catena si divide in due rami, e si parla di **fork**:

```
                 ┌── A1 ── A2
genesi ── G1 ────┤
                 └── B1 ── B2 ── B3
```

In una rete con ritardi di propagazione la situazione è inevitabile. I nodi devono quindi disporre di una regola che, a partire dagli stessi dati, li porti a scegliere lo stesso ramo.

---

## La scelta della catena

La regola più intuitiva consiste nel seguire la catena più lunga. La difficoltà può però variare, e la lunghezza non indica il lavoro effettivamente svolto:

| Ramo | Blocchi | Difficoltà | Lavoro atteso |
| ---- | ------- | ---------- | ------------- |
| A    | 1       | 8          | 256           |
| B    | 2       | 1          | 4             |

Un attaccante potrebbe costruire molti blocchi facili. Perciò ogni nodo segue la catena con il **maggior lavoro accumulato**.

---

## Il lavoro di un blocco

Il lavoro di un blocco è il numero di tentativi attesi per trovarlo:

```rust
pub fn work(&self) -> u128 {
    match self {
        BlockMetadata::PoW { difficulty, .. } => {
            1u128.checked_shl(*difficulty).unwrap_or(u128::MAX)
        }
        BlockMetadata::None | BlockMetadata::PoA => 0,
    }
}
```

Il metodo `checked_shl` restituisce `None` se lo scorrimento raggiunge o supera la dimensione del tipo. I blocchi degli altri algoritmi non hanno lavoro: non competono mai, e una catena Proof of Authority non subisce riorganizzazioni.

---

## Annullare un blocco

Gli output creati dal blocco vengono rimossi, e quelli spesi tornano disponibili:

```rust
pub fn revert_block(&mut self, block: &Block) {
    for tx in block.transactions.iter().rev() {
        for output_index in 0..tx.outputs.len() as u32 {
            self.utxos.remove(&UtxoRef {
                transaction_hash: tx.hash,
                output_index,
            });
        }

        for input in &tx.inputs {
            if let Some(utxo) = self.utxos.get_mut(&UtxoRef::from_input(input)) {
                utxo.spent_in_block = None;
            }
        }
    }
}
```

---

## Esercizio

- Implementare `BlockMetadata::work` e un metodo `Block::has_required_work`, che verifica la prova dichiarata senza accedere alla catena;
- Implementare `UtxoSet::revert_block`;
- Scrivere un test che applichi un blocco all'insieme degli output, lo annulli e verifichi che i saldi tornino quelli iniziali.

---

## I blocchi concorrenti

Finora un blocco a un'altezza già occupata viene scartato, perciò un fork resta permanente. Un blocco concorrente deve invece essere conservato, poiché il suo ramo potrebbe diventare quello con più lavoro:

```rust
fn is_competing_block(&self, block: &Block) -> bool {
    block.metadata.work() > 0
        && self.is_initialized()
        && block.previous_block_hash != self.get_current_block().hash
        && self.has_block(&block.previous_block_hash)
}
```

Un blocco è concorrente se il suo genitore è noto, ma non è l'ultimo blocco della catena. Il metodo pubblico `has_block` cerca un hash sia nella catena sia tra i blocchi concorrenti, e `add_block` scarta per primi i blocchi già noti.

---

## I blocchi concorrenti

I blocchi sono conservati accanto alla catena, nel campo `side_blocks`, una mappa indicizzata per hash. La prova si controlla prima di salvarli, in modo che occupare questa memoria abbia un costo per chi invia i blocchi:

```rust
fn add_side_block(&mut self, block: Block) -> bool {
    if !block.has_required_work() || self.side_blocks.len() >= MAX_SIDE_BLOCKS {
        warn!("Competing block {} discarded", block.print_hash());
        return false;
    }

    let hash = block.hash;

    self.side_blocks.insert(hash, block);
    self.try_reorganize(hash);

    true
}
```

---

## Il confronto tra i rami

A partire dal nuovo blocco si risale il ramo fino a incontrare un blocco della catena principale, che rappresenta l'**antenato comune**. Si confrontano solo i blocchi successivi all'antenato:

```rust
let mut branch = Vec::new();
let mut cursor = tip;

while let Some(block) = self.side_blocks.get(&cursor) {
    cursor = block.previous_block_hash;
    branch.push(block.clone());
}
```

---

## Il confronto tra i rami

Se la risalita non incontra la catena principale il ramo è incompleto, e il confronto viene rimandato. In caso contrario, un ramo sostituisce la catena solo se ha **strettamente più** lavoro: a parità, il nodo resta sulla catena che già segue.

```rust
let Some(&ancestor) = self.block_by_hash.get(&cursor) else {
    return;
};

branch.reverse();

if total_work(&branch) > total_work(&self.blocks[ancestor + 1..]) {
    self.reorganize(ancestor, branch);
}
```

---

## La riorganizzazione

Il passaggio al ramo più pesante, detto **riorganizzazione**, prevede:

- Il distacco dei blocchi successivi all'antenato, con l'annullamento dei loro effetti;
- L'applicazione dei blocchi del nuovo ramo, validando ciascuno di essi;
- Il ripristino della catena originale, se un blocco viene rifiutato;
- Il ritorno in mempool delle transazioni dei blocchi abbandonati.

La validazione può avvenire solo a questo punto, perché la difficoltà attesa e gli output spendibili dipendono dal ramo su cui il blocco si trova.

---

## La riorganizzazione

```rust
let mut removed = Vec::new();

while self.blocks.len() > ancestor + 1 {
    removed.extend(self.detach_tip());
}

for (position, block) in branch.iter().enumerate() {
    if !self.can_attach(block) {
        self.side_blocks.remove(&block.hash);

        for _ in 0..position {
            self.detach_tip();
        }

        for block in removed.into_iter().rev() {
            self.attach_block(block);
        }

        return;
    }

    // ...
}
```

---

## La riorganizzazione

Se il blocco viene accettato, esce dai blocchi concorrenti ed entra nella catena. Al termine del ciclo il nuovo ramo è stato applicato per intero:

```rust
for (position, block) in branch.iter().enumerate() {
    // ...

    self.side_blocks.remove(&block.hash);
    self.attach_block(block.clone());
}
```

---

## Il ritorno in mempool

Una transazione contenuta in un blocco abbandonato non è più confermata. Se è ancora valida sul nuovo ramo torna in attesa, mentre i blocchi abbandonati vengono conservati tra quelli concorrenti:

```rust
for block in removed {
    for tx in block.transactions.iter().filter(|tx| !tx.is_coinbase_tx()) {
        self.add_transaction(tx.clone());
    }

    self.side_blocks.insert(block.hash, block);
}
```

Le coinbase non vengono recuperate: la ricompensa del blocco abbandonato non esiste più.

---

## Esercizio

- Aggiungere `side_blocks` a `Blockchain` e implementare `has_block`, `is_competing_block` e `add_side_block`, con `MAX_SIDE_BLOCKS` di 1024, invocandoli in `add_block` dopo `is_valid`;
- Separare da `add_block` i metodi `can_attach` e `attach_block`, e implementare `detach_tip`, `try_reorganize` e `reorganize`;
- Scrivere i test che verificano il passaggio al ramo con più lavoro, la permanenza su una catena più corta ma più pesante, il ritorno in mempool e il ripristino in presenza di un ramo non valido.

---

## L'archivio e la riorganizzazione

L'archivio dei blocchi è un file a cui si aggiungono righe, mentre una riorganizzazione sostituisce blocchi già scritti.

Riscrivere il file sul posto è pericoloso: un'interruzione lascerebbe un archivio incompleto. La nuova catena viene quindi scritta in un file temporaneo, che sostituisce l'originale con una **rinomina**, un'operazione atomica: dopo un'interruzione il file contiene la versione precedente o quella nuova, mai una combinazione delle due.

Al termine il file viene riaperto, perché il precedente descrittore si riferisce al file sostituito. Il blocco di genesi non fa parte dell'archivio, perciò il metodo riceve `&self.blocks[1..]`.

---

## L'archivio e la riorganizzazione

```rust
pub fn rewrite(&mut self, blocks: &[Block]) -> io::Result<()> {
    let temporary = self.path.with_extension("tmp");
    let mut file = File::create(&temporary)?;

    for block in blocks {
        file.write_all(to_line(block)?.as_bytes())?;
    }

    file.sync_data()?;
    fs::rename(&temporary, &self.path)?;

    self.file = open_for_append(&self.path)?;

    Ok(())
}
```

---

## La sincronizzazione tra rami

Un nodo richiedeva finora i blocchi successivi al proprio ultimo blocco. Se i due nodi si trovano su rami diversi, tali blocchi non si collegano a nulla di conosciuto.

La richiesta parte quindi da alcuni blocchi prima dell'ultimo, per includere l'antenato comune:

```rust
let current_index = self.blockchain.lock().unwrap().current_index();
let from_index = current_index.saturating_sub(SYNC_OVERLAP) + 1;
```

Il valore di `SYNC_OVERLAP` determina la profondità massima di un fork da cui un nodo può riprendersi.

---

## La sincronizzazione tra rami

Un blocco ricevuto richiede la sincronizzazione se il suo genitore è sconosciuto, indipendentemente dalla sua altezza:

```rust
let is_missing_parent = {
    let mut blockchain = self.blockchain.lock().unwrap();
    let is_missing_parent = !blockchain.has_block(&block.previous_block_hash);

    blockchain.add_block(block);

    is_missing_parent
};
```

Una riorganizzazione può anche ridurre l'altezza della catena, se il ramo vincente è più corto. L'altezza dell'ultimo blocco annunciato deve quindi essere riportata entro quella attuale, per non tacere i blocchi successivi.

---

## Esercizio

- Implementare `BlockStore::rewrite` e utilizzarlo al termine di una riorganizzazione;
- Modificare la sincronizzazione affinché includa `SYNC_OVERLAP` blocchi, con un valore di 64, e si attivi in presenza di un genitore sconosciuto;
- Avviare due miner sulla stessa rete, a difficoltà bassa e a distanza di un secondo, e confrontare i file `chain.jsonl` per verificare che convergano sugli stessi blocchi;
- Avviare due miner isolati per pochi secondi, senza superare i 64 blocchi, arrestarli, collegarli tra loro e verificare che adottino una sola catena.

---

## La finalità probabilistica

Una riorganizzazione può annullare una transazione già inclusa in un blocco. Ogni blocco successivo rende però meno probabile che ciò avvenga, perché un ramo alternativo dovrebbe superare tutto il lavoro accumulato.

Per questo motivo un pagamento si considera definitivo dopo un certo numero di **conferme**, ad esempio sei blocchi in Bitcoin.

---

## L'attacco del 51%

Chi controlla la maggioranza della potenza di calcolo può produrre di nascosto un ramo più pesante e pubblicarlo in un secondo momento, annullando transazioni già confermate.

Tale attaccante non può però rubare fondi altrui né creare denaro oltre la ricompensa: le regole di validità restano applicate da ogni nodo, e un blocco che le viola viene rifiutato indipendentemente dal lavoro che lo accompagna.

---

## Questioni aperte

I nodi convergono ora su un'unica catena, anche dopo una divisione della rete. Resta da affrontare:

- La verifica di un pagamento da parte di un client che non può scaricare tutti i blocchi.
