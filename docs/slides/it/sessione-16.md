---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 16

Gli attacchi alle transazioni

---

## Una rete di sconosciuti

I nodi si scambiano transazioni e blocchi, e raggiungono lo stesso stato. Tale risultato presuppone però che ogni partecipante segua le regole.

Un nodo non può darlo per scontato: i messaggi che riceve possono provenire da un client qualsiasi, modificato per trarne vantaggio.

Una blockchain deve funzionare in presenza di partecipanti ostili, e **ogni nodo deve verificare autonomamente tutto ciò che riceve**.

---

## Il metodo

Il codice scritto finora contiene diverse lacune, che possono essere sfruttate da chi conosce il funzionamento del protocollo.

Ogni lacuna si affronta in tre passaggi:

- L'esecuzione dell'attacco, modificando il proprio client;
- L'analisi della causa;
- L'implementazione della difesa, verificata da un test che riproduce l'attacco.

Gli attacchi si eseguono sulla rete comune, composta dai client di tutti i partecipanti.

---

## Il furto

Un nodo controlla che l'output indicato da un input esista e non sia stato speso, ma non stabilisce chi abbia il diritto di spenderlo.

È quindi sufficiente selezionare gli output di un'altra chiave e firmare l'input con la propria:

```rust
for (utxo_ref, utxo) in self.utxo_set.unspent_for(victim) {
    inputs.push(TransactionInput::new(
        utxo_ref.transaction_hash,
        utxo_ref.output_index,
        &thief.public_key,
        &thief.private_key,
    ));
    total += utxo.output.amount;
}
```

---

## Esercizio

- Aggiungere al proprio client un comando `steal`, che costruisca un trasferimento a partire dagli output di un'altra chiave pubblica;
- Trasferire a se stessi i fondi di un altro partecipante;
- Controllare i saldi sugli altri nodi della rete.

---

## Il possesso degli output

Per autorizzare la spesa di un output devono valere due condizioni: la chiave dell'input deve coincidere con il destinatario dell'output, e la firma deve corrispondere a tale chiave.

```rust
pub fn has_authorized_inputs(&self, tx: &Transaction) -> bool {
    tx.inputs
        .iter()
        .all(|input| match self.utxo_set.get_utxo_for_input(input) {
            Ok(utxo) => {
                utxo.output.recipient == input.public_key
                    && input.verify(&input.public_key)
            }
            Err(_) => false,
        })
}
```

---

## Il possesso degli output

Il controllo deve essere applicato in due punti, perché una transazione può raggiungere il nodo per due strade:

- In `check_transaction`, per le transazioni in arrivo nella mempool;
- In `validate_block`, per le transazioni contenute nei blocchi ricevuti.

Limitare il controllo alla mempool lascerebbe aperta la seconda strada: chi produce un blocco potrebbe inserirvi direttamente la transazione.

---

## Esercizio

- Implementare `has_authorized_inputs` e applicarlo in `check_transaction` e `validate_block`;
- Scrivere i test che verificano il rifiuto di una spesa con una chiave diversa dal proprietario e di una firma prodotta da un'altra chiave;
- Ripetere il comando `steal` e verificare che la transazione venga rifiutata.

---

## Spendere più del dovuto

Il controllo sui totali avviene sui blocchi, ma non all'ingresso nella mempool. Una transazione i cui output superano gli input viene quindi accettata e registrata con una commissione nulla.

Il blocco che la contiene viene rifiutato e la transazione resta in attesa: ogni blocco successivo la include nuovamente, e la catena smette di avanzare.

Un singolo messaggio è quindi sufficiente a fermare un validatore.

---

## Spendere più del dovuto

La difesa consiste nel rifiutare la transazione al suo arrivo, nel metodo `add_transaction`:

```rust
if !totals.is_valid() {
    warn!(
        "Transaction {} discarded because it spends more than its inputs",
        tx_hash
    );
    return false;
}
```

---

## Il traboccamento

Gli importi sono rappresentati con il tipo `u64`, il cui valore massimo è 18.446.744.073.709.551.615. La somma di due output può superare tale valore:

| Compilazione | `u64::MAX + 2`                 | Effetto                          |
| ------------ | ------------------------------ | -------------------------------- |
| Debug        | `panic`                        | Il nodo ricevente si arresta     |
| Release      | Riparte da zero e restituisce 1 | Si crea denaro dal nulla         |

Nella seconda modalità, una transazione da 1 può generare output per un importo enorme.

---

## Il traboccamento

Il metodo `try_fold` accumula i valori e si interrompe al primo `None`, restituito da `checked_add` quando la somma non è rappresentabile:

```rust
pub fn get_output_total(&self) -> Option<u64> {
    self.outputs
        .iter()
        .try_fold(0u64, |total, output| total.checked_add(output.amount))
}
```

Lo stesso calcolo si applica agli input. Il metodo `get_transaction_totals` restituisce un nuovo errore, `TxValidationError::AmountOverflow`, se uno dei due totali non è rappresentabile.

---

## Esercizio

- Inviare alla rete una transazione i cui output superano gli input e osservare la produzione dei blocchi;
- Inviare una transazione con due output la cui somma supera `u64::MAX` e osservare il comportamento degli altri nodi;
- Implementare le due difese e i relativi test.

---

## L'hash dichiarato

L'hash di una transazione viaggia insieme al suo contenuto, e nessun nodo lo ricalcola.

L'hash di un blocco è calcolato a partire dagli hash delle transazioni e non dal loro contenuto. Sostituendo il destinatario di un output all'interno di un blocco valido, l'hash del blocco resta quindi corretto:

```rust
block.transactions[0].outputs[0].recipient = thief.public_key.clone();
```

---

## L'hash dichiarato

Il metodo `is_valid` deve ricalcolare l'hash a partire dal contenuto:

```rust
pub fn is_valid(&self) -> bool {
    self.hash == Self::create_hash(
            &self.inputs,
            &self.outputs,
            self.coinbase_block_index,
        )
        && self.has_no_duplicate_inputs()
}
```

Il metodo `add_transaction` deve anche restituire `false` se la mempool rifiuta la transazione, invece di ignorare il risultato di `add_entry`.

---

## La firma degli input

La firma di un input copre il riferimento all'output e la chiave pubblica, ma non gli output della transazione.

Un nodo che inoltra una transazione può quindi sostituirne il destinatario e ricalcolarne l'hash, mantenendo valida la firma del mittente:

```rust
let mut outputs = transfer.outputs.clone();
outputs[0].recipient = thief.public_key.clone();

let altered = Transaction::new(transfer.inputs, outputs);
```

---

## La firma degli input

I dati firmati devono comprendere tutto ciò su cui il mittente si impegna, e quindi anche la destinazione dei fondi:

```rust
hasher.update(&output_index.to_le_bytes());
hasher.update(&previous_tx_hash.as_bytes());
hasher.update(&public_key.to_bytes());

for output in outputs {
    hasher.update(&output.amount.to_le_bytes());
    hasher.update(&output.recipient.to_bytes());
}
```

I metodi `TransactionInput::new` e `verify` ricevono di conseguenza gli output della transazione.

---

## La firma degli input

Il costruttore `transfer` firma gli input dopo aver definito gli output:

```rust
pub fn transfer(
    spent: &[(Hash, u32)],
    sender: &KeyPair,
    outputs: Vec<TransactionOutput>,
) -> Self {
    let inputs = spent
        .iter()
        .map(|(hash, index)| {
            TransactionInput::new(
                *hash,
                *index,
                &sender.public_key,
                &sender.private_key,
                &outputs,
            )
        })
        .collect();

    Self::new(inputs, outputs)
}
```

---

## Esercizio

- Modificare il proprio client affinché alteri il destinatario delle transazioni che inoltra;
- Implementare il ricalcolo dell'hash e la firma degli output;
- Modificare `create_transfer` affinché raccolga i riferimenti agli output da spendere, costruisca gli output e utilizzi `Transaction::transfer`;
- Scrivere i test che verificano il rifiuto di una transazione con hash falso e di una transazione con output alterati.

---

## Questioni aperte

Ogni nodo ora rifiuta le transazioni che violano le regole. Restano da affrontare:

- L'autenticità dei blocchi ricevuti;
- Il rispetto delle regole di consenso da parte di chi produce i blocchi;
- La gestione di un validatore che smette di partecipare alla rete.
