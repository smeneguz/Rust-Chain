---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 15

La rete: i blocchi e la sincronizzazione

---

## I blocchi sulla rete

I nodi sono collegati tra loro e si scambiano le transazioni. Per concordare su un'unica catena devono ora condividere i blocchi che producono, e un nodo che si collega in ritardo deve poter recuperare quelli precedenti.

---

## L'annuncio dei blocchi

I blocchi si diffondono su un secondo topic. Gossipsub si occupa già di inoltrare i messaggi, e ogni nodo deve quindi pubblicare soltanto i blocchi di cui è autore.

Il nodo ricorda l'altezza dell'ultimo blocco esaminato, inizialmente quella della catena, e confronta l'autore dei blocchi successivi con la propria identità:

```rust
for block in blocks {
    if block.author == self.identity {
        let data = serde_json::to_vec(&block).expect("Unable to encode a block");

        if !self.publish(self.blocks_topic.clone(), data) {
            return;
        }
    }

    self.last_announced_block = block.index;
}
```

---

## L'annuncio dei blocchi

I blocchi da esaminare si ottengono con un nuovo metodo di `Blockchain`, che ne limita il numero:

```rust
pub fn get_blocks_from(&self, index: u32, limit: usize) -> Vec<Block> {
    self.blocks
        .iter()
        .filter(|block| block.index >= index)
        .take(limit)
        .cloned()
        .collect()
}
```

Un blocco ricevuto dalla rete viene decodificato e passato al metodo `add_block`, come avviene per le transazioni.

---

## Esercizio

- Aggiungere il topic `rustchain-blocks` e implementare `get_blocks_from`, `announce_blocks`, da invocare insieme a `announce_transactions`, e `receive_block`, con `MAX_BLOCKS_PER_BATCH` di 256;
- Aggiungere a `start_network` il parametro con la chiave pubblica del nodo;
- Creare un file di genesi con due validatori e copiarlo su entrambi i nodi;
- Avviare i nodi, eseguire un trasferimento e verificare che i saldi coincidano sui due nodi.

---

## La sincronizzazione

Gossipsub consegna i messaggi ai nodi collegati nel momento della pubblicazione. Un nodo che si collega in ritardo non riceve i blocchi precedenti e non può quindi collegare alla propria catena quelli nuovi.

Il recupero del passato richiede un'interazione diversa, in cui un nodo chiede a uno specifico peer i blocchi mancanti: il protocollo **request-response** di libp2p apre un flusso, invia una richiesta e attende la risposta.

---

## La sincronizzazione

La richiesta indica l'altezza da cui partire, e la risposta contiene i blocchi corrispondenti:

```rust
pub struct SyncRequest {
    pub from_index: u32,
}

pub struct SyncResponse {
    pub blocks: Vec<Block>,
}

pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
    pub sync: request_response::json::Behaviour<SyncRequest, SyncResponse>,
}
```

Le due struct derivano `Serialize`, `Deserialize`, `Debug` e `Clone`. Il protocollo viene registrato con il nome `/rustchain/sync/1`, e i suoi messaggi utilizzano lo stesso formato JSON.

---

## La richiesta

Il nodo richiede i blocchi successivi all'ultimo in suo possesso:

```rust
fn request_sync(&mut self, peer: PeerId) {
    let from_index = self.blockchain.lock().unwrap().current_index() + 1;

    self.swarm
        .behaviour_mut()
        .sync
        .send_request(&peer, SyncRequest { from_index });
}
```

La richiesta viene inviata in due occasioni: alla connessione con un peer e quando un blocco ricevuto ha un'altezza superiore a quella attesa, rivolgendosi al peer indicato da `propagation_source`.

---

## La risposta

Il peer risponde attraverso il canale associato alla richiesta. Il numero di blocchi per risposta è limitato, per contenere le dimensioni del messaggio:

```rust
fn answer_sync(
    &mut self,
    request: SyncRequest,
    channel: ResponseChannel<SyncResponse>,
) {
    let blocks = self
        .blockchain
        .lock()
        .unwrap()
        .get_blocks_from(request.from_index, MAX_BLOCKS_PER_BATCH);

    // ...
}
```

---

## La risposta

I blocchi si inviano attraverso il canale. L'invio può fallire, ad esempio se il peer si è nel frattempo disconnesso:

```rust
if self
    .swarm
    .behaviour_mut()
    .sync
    .send_response(channel, SyncResponse { blocks })
    .is_err()
{
    warn!("Unable to answer a synchronization request");
}
```

---

## L'applicazione dei blocchi

I blocchi si aggiungono mantenendo l'accesso esclusivo alla catena, per evitare che il consenso produca un blocco su uno stato parziale.

Una risposta che contiene il numero massimo di blocchi indica che potrebbero essercene altri, e il nodo effettua quindi una nuova richiesta.

---

## L'applicazione dei blocchi

```rust
fn receive_sync(&mut self, peer: PeerId, response: SyncResponse) {
    let has_more = response.blocks.len() == MAX_BLOCKS_PER_BATCH;

    {
        let mut blockchain = self.blockchain.lock().unwrap();

        for block in response.blocks {
            blockchain.add_block(block);
        }
    }

    if has_more {
        self.request_sync(peer);
    }
}
```

---

## Esercizio

- Aggiungere il protocollo al behaviour con `request_response::json::Behaviour::new`, gestire l'evento `NodeBehaviourEvent::Sync` in `handle_event` e implementare `request_sync`, `answer_sync` e `receive_sync`;
- Scrivere un test in cui un nodo con il solo blocco di genesi si collega a un peer con una catena più lunga;
- Avviare due validatori, eseguire un trasferimento, avviare un terzo nodo e verificare che raggiunga la stessa altezza e gli stessi saldi.

---

## Esercizio

Avviare due validatori, inserendo in ciascuna configurazione l'indirizzo dell'altro, e lasciare che producano alcuni blocchi.

Arrestare uno dei due, cancellarne il file `chain.jsonl` e riavviarlo. Ripetere la prova dall'inizio partendo dall'altro validatore: l'esito dipende da quale dei due produce il primo blocco. Eseguire i nodi con `RUST_LOG=info` e confrontare altezza e hash dei blocchi: cosa accade?

---

## Un validatore senza archivio

Nella Proof of Authority a ogni altezza corrisponde un solo validatore: due nodi che seguono le regole non dovrebbero mai produrre blocchi diversi alla stessa altezza.

Un nodo che ha perso il proprio archivio, o che si collega per la prima volta, riparte però dal blocco di genesi, e il consenso si avvia prima che la sincronizzazione sia conclusa. Il timestamp della genesi è lontano nel tempo, e il block time risulta quindi già trascorso: se il turno è il suo, il validatore produce subito un nuovo blocco.

---

## Un validatore senza archivio

Il blocco così prodotto occupa un'altezza già assegnata. I blocchi ricevuti con la sincronizzazione vengono scartati, perché non si collegano al nuovo blocco, e il nodo resta isolato dal resto della rete.

Dato che i turni si susseguono, anche gli altri validatori si fermano in attesa di un blocco che non ricevono: la catena smette di avanzare.

Un validatore non deve produrre blocchi finché non conosce lo stato della catena.

---

## L'attesa della sincronizzazione

Un canale della libreria standard permette al thread della rete di comunicare il completamento della prima sincronizzazione. La funzione `start_network` ne restituisce l'estremità di ricezione:

```rust
pub fn start_network(
    settings: NetworkSettings,
    blockchain: Arc<Mutex<Blockchain>>,
    identity: PublicKey,
) -> Receiver<()> {
    let (synchronized, receiver) = mpsc::channel();

    // ...

    receiver
}
```

---

## L'attesa della sincronizzazione

La rete invia il segnale dopo aver applicato una risposta incompleta, che indica l'assenza di ulteriori blocchi:

```rust
if has_more {
    self.request_sync(peer);
} else {
    let _ = self.synchronized.send(());
}
```

Il segnale può essere inviato più volte, e l'eventuale errore di invio non ha conseguenze: l'attesa riguarda il solo avvio del nodo.

---

## L'attesa della sincronizzazione

Il comando `run` attende il segnale prima di avviare il consenso:

```rust
if !config.nodes.is_empty() {
    let _ = synchronized.recv_timeout(INITIAL_SYNC_TIMEOUT);
}
```

Il limite di tempo evita che più validatori avviati contemporaneamente si attendano a vicenda. Un nodo non ritenta la connessione: è opportuno avviare i nodi a distanza di almeno un secondo.

Un nodo contatta i peer elencati solo all'avvio: ogni validatore deve quindi elencare gli altri nella propria configurazione, per poterli ritrovare dopo un riavvio.

---

## Esercizio

- Modificare `start_network` e `receive_sync` affinché segnalino il completamento della prima sincronizzazione;
- Avviare la rete prima del consenso nel comando `run` e attendere il segnale con `INITIAL_SYNC_TIMEOUT` di 5 secondi;
- Scrivere un test che verifichi che il segnale arrivi dopo l'applicazione dei blocchi;
- Ripetere la cancellazione dell'archivio e il riavvio dei validatori, e verificare che la catena riprenda con gli stessi blocchi su entrambi i nodi.

---

## Esercizio

La rete è composta da client scritti in modo indipendente:

- Concordare un file di genesi comune e impostare `host` a `0.0.0.0`;
- Collegare il proprio client a quello di un altro partecipante;
- Eseguire dei trasferimenti e verificare che tutti i nodi concordino su altezza e saldi;
- In caso di disaccordo, individuare il campo o la regola che lo ha causato.

---

## Questioni aperte

I nodi sono ora in grado di scambiarsi transazioni e blocchi, e di raggiungere lo stesso stato. Restano da affrontare:

- La verifica del rispetto dei turni nei blocchi ricevuti;
- Il comportamento della rete quando un partecipante smette di seguire le regole.
