---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 13

La persistenza

---

## Un nodo senza memoria

La catena, gli output non spesi e la mempool risiedono nella memoria del processo. Quando il nodo viene arrestato, tutto ciò che è accaduto dalla genesi in poi va perso.

Al riavvio, i trasferimenti eseguiti sono scomparsi e la catena ricomincia dal primo blocco.

---

## Esercizio

Avviare il nodo ed eseguire un trasferimento. Attendere il blocco successivo e controllare i saldi.

Arrestare il nodo, riavviarlo e controllare nuovamente i saldi: cosa accade?

---

## Cosa conservare

Non tutti i dati del nodo hanno la stessa importanza:

| Dato             | Origine                               | Da conservare |
| ---------------- | ------------------------------------- | ------------- |
| Blocchi          | Prodotti e non ricalcolabili          | Sì            |
| Output non spesi | Si ottengono riapplicando i blocchi   | No            |
| Saldi            | Si ottengono dagli output non spesi   | No            |
| Mempool          | Transazioni in attesa, temporanee     | No            |

I blocchi sono l'unica **fonte di verità**. Conservare anche i dati derivati introdurrebbe il rischio che i due archivi non siano più concordi.

---

## La conversione in testo

Per essere scritto su disco, un blocco deve essere convertito in una sequenza di byte da cui poterlo ricostruire. L'operazione è detta **serializzazione**.

L'implementazione utilizza **JSON**, un formato testuale leggibile e disponibile in ogni linguaggio, attraverso le librerie `serde` e `serde_json`:

```bash
cargo add -p chaincore serde --features derive
cargo add -p chaincore serde_json
```

Hash, chiavi pubbliche e firme sono rappresentati come stringhe esadecimali.

---

## La conversione in testo

```json
{
	"hash": "6adab62e...",
	"inputs": [
		{
			"previous_tx_hash": "0a007951...",
			"output_index": 0,
			"signature": "c841bb45...",
			"public_key": "8693115e..."
		}
	],
	"outputs": [
		{ "recipient": "cdcdcdcd...", "amount": 30 }
	],
	"coinbase_block_index": null
}
```

---

## La serializzazione

La libreria `serde` genera il codice di conversione attraverso le macro `Serialize` e `Deserialize`. I campi di tipo `Hash`, `PublicKey` e `Signature` richiedono però una rappresentazione specifica, indicata con l'attributo `serde(with)`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransactionOutput {
    #[serde(with = "hex_public_key")]
    pub recipient: PublicKey,
    pub amount: u64,
}
```

L'attributo indica il modulo che contiene le funzioni `serialize` e `deserialize` da utilizzare per quel campo. I moduli sono definiti in `crypto/serialization.rs`.

---

## La serializzazione

```rust
pub mod hex_public_key {
    use super::*;

    pub fn serialize<S: Serializer>(
        value: &PublicKey,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(value.to_bytes()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<PublicKey, D::Error> {
        let bytes: <PublicKey as CryptoKey>::Bytes = decode_hex(deserializer)?
            .try_into()
            .map_err(|_| Error::custom("Invalid public key length"))?;

        Ok(PublicKey::from_bytes(&bytes))
    }
}
```

La funzione `decode_hex` legge una stringa e la converte in byte con `hex::decode`. I moduli `hex_hash` e `hex_signature` seguono lo stesso schema, ma i rispettivi `from_bytes` restituiscono un `Option`.

---

## La decodifica della firma

La lettura di una firma salvata richiede l'operazione inversa di `to_bytes`. Il trait `CryptoSignature` è esteso con un metodo che restituisce `None` se i byte non rappresentano una firma:

```rust
pub trait CryptoSignature: Sized {
    type Bytes;

    fn to_bytes(&self) -> Self::Bytes;
    fn from_bytes(bytes: &Self::Bytes) -> Option<Self>;
}
```

Il vincolo `Sized` è necessario per poter restituire `Self` all'interno di un `Option`.

---

## Il blocco

Il blocco segue lo stesso schema, e contiene direttamente le proprie transazioni:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Block {
    pub index: u32,
    #[serde(with = "hex_hash")]
    pub hash: Hash,
    #[serde(with = "hex_hash")]
    pub previous_block_hash: Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction>,
    #[serde(with = "hex_public_key")]
    pub author: PublicKey,
    #[serde(with = "hex_signature")]
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

---

## Esercizio

- Implementare i moduli `hex_hash`, `hex_public_key` e `hex_signature`;
- Implementare `from_bytes` di `CryptoSignature` per i tre backend, con `Signature::from_slice` per secp256k1 e `Signature::decode` per ML-DSA;
- Aggiungere `Serialize` e `Deserialize` a `Transaction`, `TransactionInput`, `TransactionOutput`, `Block` e `BlockMetadata`;
- Scrivere i test che convertono una transazione e un blocco in JSON e viceversa, verificando che il risultato coincida con l'originale.

---

## L'archivio dei blocchi

I blocchi sono aggiunti alla catena uno alla volta e non vengono modificati. L'archivio può quindi essere un file a cui **aggiungere** una riga per ogni blocco, senza mai riscriverlo:

```rust
pub struct BlockStore {
    file: File,
}

pub fn open(path: &Path) -> io::Result<Self> {
    let file = OpenOptions::new()
        .read(true)
        .create(true)
        .append(true)
        .open(path)?;

    Ok(Self { file })
}
```

---

## La scrittura su disco

Il sistema operativo può trattenere i dati scritti in una propria area di memoria prima di trasferirli sul disco. Il metodo `sync_data` attende il completamento del trasferimento, in modo che il blocco sopravviva anche a un'interruzione improvvisa:

```rust
pub fn append(&mut self, block: &Block) -> io::Result<()> {
    let mut line = serde_json::to_string(block)?;
    line.push('\n');

    self.file.write_all(line.as_bytes())?;
    self.file.sync_data()
}
```

---

## La lettura dell'archivio

La lettura riporta il cursore all'inizio del file e decodifica una riga alla volta:

```rust
pub fn read_blocks(&mut self) -> io::Result<Vec<Block>> {
    let mut content = String::new();

    self.file.seek(SeekFrom::Start(0))?;
    self.file.read_to_string(&mut content)?;

    let mut blocks = Vec::new();

    for line in content.lines() {
        blocks.push(serde_json::from_str(line)?);
    }

    Ok(blocks)
}
```

---

## Esercizio

- Implementare `BlockStore` in `blockchain/block_store.rs`, con i metodi `open`, `append` e `read_blocks`;
- Scrivere un test che aggiunga due blocchi all'archivio, riapra il file e verifichi che i blocchi letti coincidano con gli originali.

---

## Il salvataggio dei blocchi

Tutti i blocchi passano dal metodo `add_block`, indipendentemente dalla loro provenienza. È quindi sufficiente salvarli in quel punto, dopo aver superato ogni verifica e prima di aggiungerli alla catena:

```rust
if let Some(store) = &mut self.store {
    if let Err(cause) = store.append(&block) {
        error!("Unable to store block {}: {}", block.print_hash(), cause);
    }
}
```

Il campo `store` di `Blockchain` è un `Option<BlockStore>`, e il nodo può quindi funzionare anche in assenza di un archivio, come avviene nei test.

---

## Il ripristino

Al riavvio, i blocchi letti sono riapplicati con `add_block`:

```rust
pub fn restore_from(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut store = BlockStore::open(path)?;

    for block in store.read_blocks()? {
        let index = block.index;

        if !self.add_block(block) {
            return Err(format!("Stored block {} is not valid", index).into());
        }
    }

    self.store = Some(store);

    Ok(())
}
```

---

## Il ripristino

Riapplicando i blocchi, gli output non spesi si ricostruiscono da soli, e ogni blocco è sottoposto alle stesse verifiche di un blocco nuovo.

Il campo `store` è valorizzato al termine del ciclo, per evitare che i blocchi appena letti vengano scritti una seconda volta.

Il blocco di genesi non viene salvato, perché deriva dal file di genesi. Il comando `run` ripristina l'archivio subito dopo aver creato la catena:

```rust
blockchain
    .lock()
    .unwrap()
    .restore_from(&directory.join("chain.jsonl"))?;
```

---

## Esercizio

- Aggiungere il campo `store` a `Blockchain`, il salvataggio in `add_block` e il metodo `restore_from`;
- Modificare il comando `run` affinché ripristini la catena;
- Scrivere un test che riavvii una catena dal proprio archivio e verifichi altezza e ultimo blocco, attivando l'archivio con `restore_from` su un file non ancora esistente, e un test che verifichi che i blocchi ripristinati non vengano salvati due volte;
- Eseguire un trasferimento, riavviare il nodo e controllare i saldi.

---

## Un archivio alterato

Il file risiede sul disco del nodo e può essere modificato. Non è dunque sufficiente leggerlo: ciò che contiene deve superare le stesse verifiche applicate a qualunque altro blocco.

Un blocco rifiutato durante il ripristino impedisce l'avvio del nodo. Proseguire ignorandolo produrrebbe infatti una catena incompleta, su cui il nodo continuerebbe a lavorare senza accorgersene.

---

## Esercizio

Arrestare il nodo, cancellare da `chain.jsonl` una riga intermedia e riavviarlo. Il nodo si avvia? Cosa accade ai saldi?

---

## Un blocco mancante

Senza la riga cancellata, i blocchi successivi non si collegano più alla catena. Il metodo `add_block` li conserva tra quelli in attesa e restituisce `true`: il ripristino li considera accettati, e il nodo prosegue con una catena incompleta.

Un blocco accettato non è dunque necessariamente collegato alla catena. Il ripristino deve controllare che l'altezza sia quella del blocco appena letto:

```rust
if !self.add_block(block) || self.current_index() != index {
    return Err(format!("Stored block {} is not valid", index).into());
}
```

---

## Esercizio

- Modificare `restore_from` affinché rifiuti un archivio con un blocco mancante;
- Scrivere un test che cancelli una riga intermedia dal file e verifichi il rifiuto;
- Ripetere la cancellazione e verificare che il nodo si rifiuti di avviarsi.

---

## La scrittura interrotta

Un nodo può essere arrestato in qualunque istante, anche durante una scrittura. In questo caso l'ultima riga del file risulta incompleta, e la sua decodifica fallisce.

Il carattere di fine riga viene scritto per ultimo: una riga che ne è priva non è mai stata completata, e può essere scartata senza perdere alcun blocco confermato.

---

## La scrittura interrotta

La lettura individua l'ultimo carattere di fine riga, e rimuove dal file ciò che lo segue. Un errore in una riga completa impedisce invece l'avvio:

```rust
let complete = content.rfind('\n').map_or(0, |position| position + 1);

if complete < content.len() {
    self.file.set_len(complete as u64)?;
}

let mut blocks = Vec::new();

for line in content[..complete].lines() {
    blocks.push(serde_json::from_str(line)?);
}
```

---

## Esercizio

- Modificare `read_blocks` affinché scarti una riga incompleta, e scrivere il relativo test;
- Arrestare il nodo con Ctrl-C, rimuovere con `truncate -s -12` gli ultimi caratteri da `chain.jsonl` e riavviarlo;
- Arrestare il nodo, modificare il `timestamp` di un blocco nel file e verificare che il nodo si rifiuti di avviarsi.

---

## Questioni aperte

Il nodo conserva ora la propria catena tra un avvio e l'altro. Restano da affrontare:

- La comunicazione tra i nodi, necessaria per condividere transazioni e blocchi;
- La verifica del rispetto dei turni nei blocchi prodotti.
