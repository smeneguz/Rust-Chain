---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 14

La rete: libp2p, la connessione e le transazioni

---

## Dal nodo alla rete

Un nodo isolato produce blocchi che nessun altro può vedere, e le transazioni che riceve restano nella sua mempool.

Per collegare più nodi è necessario definire:

- Il formato con cui i dati viaggiano sulla rete;
- Il modo in cui i nodi si connettono tra loro;
- La propagazione di transazioni e blocchi;
- Il recupero dei blocchi da parte di un nodo che si collega in ritardo.

---

## Un formato comune

Due nodi possono comunicare solo se interpretano i dati allo stesso modo, e ciò vale anche quando il loro codice è stato scritto da persone diverse.

Il formato dei messaggi è quindi parte del **protocollo** della blockchain, al pari delle regole di consenso.

L'implementazione utilizza sulla rete lo stesso **JSON** con cui conserva i blocchi su disco: hash, chiavi pubbliche e firme sono stringhe esadecimali, e i tipi coinvolti sono già convertibili.

---

## Un formato comune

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

## libp2p

Creare un layer di rete per una blockchain è un compito complesso: occorre gestire aspetti come la scoperta dei peer, le connessioni, la trasmissione dei messaggi e la sicurezza.

Per semplificare questo processo, è possibile utilizzare una libreria come libp2p, che fornisce un framework modulare per costruire reti peer-to-peer.

---

## libp2p

[libp2p](https://libp2p.io/) è una libreria open-source nata inizialmente per IPFS ma evolutasi in uno stack di networking a sé stante, e offre strumenti e protocolli per costruire reti peer-to-peer.

È disponibile in diversi linguaggi di programmazione, tra cui JavaScript, Go e Rust, ed è progettata per essere flessibile e modulare: gli sviluppatori possono scegliere i componenti più adatti alle proprie esigenze.

---

## libp2p

Per utilizzare libp2p in modo efficace occorre conoscerne i componenti principali:

- **Addressing**, ovvero come i peer si identificano e si connettono tra loro;
- **Protocolli**, che definiscono le regole per la comunicazione tra i peer;
- **Trasporto**, che riguarda i mezzi attraverso cui i messaggi sono trasmessi (ad esempio TCP, WebSockets, etc.);
- **Routing**, che si occupa di instradare i messaggi tra i peer;
- **Security**, che include le misure per proteggere la rete da attacchi e garantire la privacy dei dati.

---

## libp2p

Sebbene sia una componente necessaria e molto complessa di una rete blockchain, il layer di rete è utilizzato principalmente per la comunicazione tra i nodi, e non è direttamente coinvolto nella validazione delle transazioni o nella creazione dei blocchi.

I meccanismi di sicurezza e crittografia implementati a questo livello non sono dunque necessariamente gli stessi utilizzati all'interno del resto della blockchain, e possono essere progettati in modo indipendente per soddisfare le esigenze specifiche della rete.

---

## Addressing

libp2p è progettato per funzionare in maniera flessibile su diversi tipi di reti e protocolli di trasporto, e per questo utilizza un sistema di addressing basato sul concetto di `multiaddress`, spesso abbreviato in `multiaddr`.

Un multiaddress codifica su una stringa un "percorso" che un peer può utilizzare per connettersi ad un altro peer, e include informazioni sul protocollo di trasporto, l'indirizzo IP, la porta e altri dettagli necessari per stabilire una connessione.

Ad esempio: `/ip4/192.168.0.1/udp/123` indica un indirizzo IPv4, con protocollo UDP e porta 123. I percorsi su un multiaddress sono separati da `/`.

---

## Addressing

L'uso dei multiaddress permette di _comporre_ all'interno di un unico indirizzo tutte le informazioni necessarie per connettersi ad un peer, indipendentemente dal protocollo di trasporto utilizzato.

Questo rende libp2p molto flessibile, poiché consente di utilizzare diversi protocolli di trasporto (come TCP, WebSockets, QUIC, etc.) senza dover modificare il modo in cui i peer si identificano o si connettono tra loro.

---

## Addressing

Ogni _peer_ in una rete libp2p è identificato da un `PeerId`, un identificatore univoco generato a partire da una chiave pubblica.

Il `PeerId` identifica i peer all'interno della rete e permette di stabilire connessioni sicure tra di essi, poiché la chiave pubblica da cui deriva il `PeerId` consente di verificare l'identità del peer e di garantire la sicurezza delle comunicazioni.

Tale PeerId è incluso all'interno del multiaddress, ad esempio `/ip4/192.168.0.1/udp/123/p2p/QmYyQSo1c1Ym7orWxLYvCrM2EmxFTANf8wXmmE7DWjhx5N` indica un indirizzo IPv4, con protocollo UDP, porta 123 e PeerId `QmYyQSo1c1Ym7orWxLYvCrM2EmxFTANf8wXmmE7DWjhx5N`.

---

## Addressing

I PeerId sono ricavati da una chiave pubblica, e sono rappresentati in formato **base58**, lo stesso formato utilizzato per gli indirizzi di Bitcoin.

All'interno di un multiaddress, il PeerId è rappresentato con il prefisso `/p2p/`, seguito dal PeerId stesso.

Ogni nodo, per poter comunicare con altri peer, deve conoscere il loro PeerId e il relativo multiaddress, che può essere ottenuto attraverso meccanismi di peer discovery o tramite configurazione manuale.

---

## Protocolli

All'interno di libp2p, il concetto di protocollo è utilizzato per definire astrazioni come il _trasporto_, l'_identità dei peer_ o l'_indirizzamento_.

Oltre ai protocolli builtin, un'app che utilizza libp2p definisce spesso dei protocolli personalizzati per gestire specifiche funzionalità o tipi di messaggi all'interno della rete.

---

## Protocolli

Un protocollo ha alcune caratteristiche principali:

- Un **Protocol ID**, ovvero una stringa univoca che identifica il protocollo all'interno della rete. Ad esempio, un protocollo potrebbe avere un Protocol ID come `/myapp/1.0.0`.
- Un **Handler**, ovvero una funzione chiamata quando un peer riceve un messaggio che utilizza quel protocollo. L'handler elabora il messaggio e, se necessario, risponde al peer.
- Uno **Stream**, ovvero un canale di comunicazione bidirezionale stabilito tra i peer quando utilizzano un protocollo.

---

## Protocolli

Quando si apre uno stream di comunicazione tra due nodi, libp2p negozia il protocollo inviando l'id del protocollo che si desidera utilizzare: se il peer remoto non supporta quel protocollo risponde `na`, e chi ha aperto lo stream può proporne un altro; altrimenti il peer risponde con l'id del protocollo stesso per confermare che è supportato; questo processo è detto di _protocol negotiation_.

---

## Protocolli

Un protocollo può essere registrato in due modi:

- In modo diretto, ovvero attraverso la registrazione di un handler per un protocol id specifico;
- In modo dinamico, disponibile in alcune implementazioni di libp2p, ovvero attraverso la registrazione di un handler per un protocol id e una funzione di _match_, che sarà usata in caso di match non esatto tra il protocol id negoziato e quello registrato. La funzione di match permette di gestire situazioni in cui si voglia supportare più versioni di un protocollo, ad esempio `/myapp/1.0.0` e `/myapp/2.0.0`, senza dover registrare un handler per ogni versione specifica.

---

## Trasporto

Il trasporto è il mezzo attraverso cui i messaggi sono trasmessi tra i peer all'interno di una rete libp2p.

libp2p supporta diversi protocolli di trasporto, tra cui TCP, WebSockets, QUIC e altri, e lascia agli sviluppatori la scelta del protocollo più adatto.

La scelta più comune è TCP, che offre garanzie di affidabilità e ordine nella trasmissione dei messaggi, ma in alcuni casi può essere preferibile utilizzare QUIC, basato su UDP, a seconda delle esigenze specifiche dell'applicazione.

---

## Routing

Il routing è il processo attraverso cui un peer individua gli altri peer di una rete libp2p e il modo per raggiungerli.

In libp2p l'algoritmo di routing più comune è il Kademlia, un algoritmo distribuito basato su una struttura di dati chiamata _Distributed Hash Table_ (DHT).

Dal momento che al suo avvio la rete è vuota, è necessario che i peer si connettano ad altri peer già _noti_ per poter scoprire ulteriori peer e costruire la propria tabella di routing. Questo processo è detto di _bootstrapping_.

---

## Sicurezza

libp2p integra al suo interno i meccanismi crittografici necessari per verificare l'identità dei peer e garantire la sicurezza delle comunicazioni tra di essi.

Non è tuttavia presente, all'interno di libp2p, un meccanismo di difesa da attacchi di tipo _Sybil_ o _Eclipse_.

---

## Sicurezza

In un attacco di tipo Sybil l'attaccante crea molteplici identità false (o "Sybil") per cercare di influenzare o manipolare la rete, ad esempio creando nodi falsi con cui ottenere il controllo della rete o diffondere informazioni false.

In un attacco di tipo Eclipse l'attaccante cerca di isolare un nodo o un gruppo di nodi all'interno della rete, impedendo loro di comunicare con altri peer legittimi e controllando tutte le comunicazioni in entrata e in uscita da quei nodi.

---

## Sicurezza

Gli attacchi di tipo Sybil ed Eclipse possono essere mitigati con meccanismi di autenticazione e di reputazione all'interno della rete, ad esempio con sistemi di voto o di reputazione che identificano e isolano i nodi malintenzionati. Tali meccanismi non fanno parte di quelli di sicurezza integrati in libp2p, e devono essere implementati a livello applicativo se si desidera proteggere la rete da questi attacchi.

---

## Lo Switch

Uno dei componenti principali di libp2p è lo _Switch_, noto anche come _Swarm_, che gestisce le connessioni tra i peer, l'instradamento dei messaggi e la negoziazione dei protocolli.

Un'applicazione che utilizza libp2p interagisce principalmente con lo Switch, che fornisce un'interfaccia per inviare e ricevere messaggi, gestire le connessioni e negoziare i protocolli.

---

## Il nodo libp2p

La libreria si aggiunge al pacchetto `chaincore`, insieme a Tokio:

```bash
cargo add -p chaincore libp2p --features gossipsub,json,macros,noise,request-response,tcp,tokio,yamux
cargo add -p chaincore tokio --features full
```

---

## Il behaviour

Un nodo deve parlare più protocolli. La macro `NetworkBehaviour` combina in una struct i behaviour che il nodo utilizza, e genera un enum con gli eventi di ciascuno di essi:

```rust
#[derive(NetworkBehaviour)]
pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
}
```

Il protocollo **gossipsub**, descritto in seguito, diffonde i messaggi tra i nodi interessati.

---

## La creazione dello Swarm

```rust
pub fn create_swarm() -> Result<Swarm<NodeBehaviour>, Box<dyn Error>> {
    let swarm = SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| {
            // ...
        })?
        .with_swarm_config(|config| {
            config.with_idle_connection_timeout(IDLE_CONNECTION_TIMEOUT)
        })
        .build();

    Ok(swarm)
}
```

L'identità creata da `with_new_identity` riguarda il solo livello di rete ed è distinta dalla coppia di chiavi che firma i blocchi.

---

## La creazione dello Swarm

La chiusura riceve la chiave del peer, utilizzata da gossipsub per firmare i messaggi. Si aumenta la dimensione massima, dato che un blocco può contenere molte transazioni:

```rust
.with_behaviour(|key| {
    let config = gossipsub::ConfigBuilder::default()
        .max_transmit_size(MAX_MESSAGE_SIZE)
        .build()?;

    let gossipsub = gossipsub::Behaviour::new(
        gossipsub::MessageAuthenticity::Signed(key.clone()),
        config,
    )?;

    Ok(NodeBehaviour { gossipsub })
})?
```

---

## La configurazione

Il file `config.json` indica l'indirizzo su cui il nodo resta in ascolto e i multiaddress dei peer a cui collegarsi all'avvio:

```json
{
	"port": 23102,
	"host": "127.0.0.1",
	"nodes": ["/ip4/127.0.0.1/tcp/23101"]
}
```

Non è necessario elencare tutti i nodi: è sufficiente che ciascun nodo sia collegato al resto della rete attraverso almeno un peer.

---

## Un thread per la rete

Il consenso e la console utilizzano codice bloccante, mentre libp2p è asincrono. La rete viene quindi eseguita in un thread dedicato, che possiede il proprio runtime Tokio:

```rust
pub fn start_network(settings: NetworkSettings) {
    thread::spawn(move || {
        let runtime = Runtime::new()
            .expect("Unable to start the network runtime");

        runtime.block_on(async move {
            match Network::new(settings) {
                Ok(network) => network.run().await,
                Err(error) => error!("Unable to start the network: {}", error),
            }
        });
    });
}
```

---

## L'avvio della rete

La struct `NetworkSettings` contiene la stringa `listen_address` e il vettore di stringhe `peers`. La struct `Network` crea lo Swarm, si mette in ascolto e si connette ai peer indicati:

```rust
pub fn new(settings: NetworkSettings) -> Result<Self, Box<dyn Error>> {
    let mut swarm = create_swarm()?;

    swarm.listen_on(settings.listen_address.parse()?)?;

    for peer in &settings.peers {
        swarm.dial(peer.parse::<Multiaddr>()?)?;
    }

    Ok(Self { swarm })
}
```

---

## Il ciclo degli eventi

Il metodo `run` attende gli eventi prodotti dallo Swarm, con il metodo `select_next_some` del trait `libp2p::futures::StreamExt`:

```rust
pub async fn run(mut self) {
    loop {
        match self.swarm.select_next_some().await {
            SwarmEvent::NewListenAddr { address, .. } => {
                info!("Listening on {}", address);
            }
            SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                info!("Connected to peer {}", peer_id);
            }
            _ => {}
        }
    }
}
```

---

## Esercizio

- Creare il modulo `network` con `NetworkSettings`, `start_network`, `create_swarm` e `Network`, con `IDLE_CONNECTION_TIMEOUT` di un'ora e `MAX_MESSAGE_SIZE` di 8 MiB;
- Avviare la rete dal comando `run`, in ascolto su `/ip4/<host>/tcp/<port>` e collegandosi ai `nodes` della configurazione;
- Creare la configurazione di due nodi con porte diverse, lasciando vuoto `nodes` nel primo e inserendo il suo indirizzo tra i `nodes` del secondo;
- Avviare con `RUST_LOG=info` prima il primo nodo e poi il secondo, e verificare che si connettano.

---

## La diffusione dei messaggi

Una transazione deve raggiungere tutti i nodi, anche quelli a cui il mittente non è collegato. Il protocollo **gossipsub** adotta il modello _publish-subscribe_:

- I messaggi vengono pubblicati su un **topic**, identificato da un nome;
- Un nodo riceve i messaggi dei topic a cui si è iscritto;
- Ogni nodo inoltra i messaggi ricevuti ad alcuni dei peer iscritti allo stesso topic, e scarta quelli già visti.

Un messaggio si diffonde quindi di nodo in nodo, senza che il mittente debba conoscere l'intera rete.

---

## L'iscrizione ai topic

Il nodo si iscrive a un topic dedicato alle transazioni:

```rust
let transactions_topic = IdentTopic::new(TRANSACTIONS_TOPIC);

swarm
    .behaviour_mut()
    .gossipsub
    .subscribe(&transactions_topic)?;
```

Il metodo `behaviour_mut` fornisce l'accesso ai protocolli contenuti nello Swarm.

---

## L'annuncio delle transazioni

La console aggiunge le transazioni alla mempool senza conoscere l'esistenza della rete. Il nodo può quindi controllare la mempool a intervalli regolari e annunciare le transazioni nuove.

Il costrutto `tokio::select!` attende contemporaneamente più operazioni ed esegue il ramo della prima che si completa:

```rust
let mut announcements = interval(ANNOUNCE_INTERVAL);

loop {
    tokio::select! {
        event = self.swarm.select_next_some() => self.handle_event(event),
        _ = announcements.tick() => self.announce_transactions(),
    }
}
```

---

## L'annuncio delle transazioni

L'insieme `known_transactions` contiene le transazioni già inviate o ricevute, in modo da non annunciarle più di una volta:

```rust
for entry in entries {
    if self.known_transactions.contains(&entry.tx.hash) {
        continue;
    }

    let data = serde_json::to_vec(&entry.tx)
        .expect("Unable to encode a transaction");

    if self.publish(self.transactions_topic.clone(), data) {
        self.known_transactions.insert(entry.tx.hash);
    }
}
```

---

## La pubblicazione

La pubblicazione fallisce se nessun peer è iscritto al topic. In questo caso la transazione non viene segnata come annunciata e il tentativo si ripete al controllo successivo:

```rust
fn publish(&mut self, topic: IdentTopic, data: Vec<u8>) -> bool {
    match self.swarm.behaviour_mut().gossipsub.publish(topic, data) {
        Ok(_) => true,
        Err(gossipsub::PublishError::NoPeersSubscribedToTopic) => false,
        Err(error) => {
            warn!("Unable to publish a message: {}", error);
            true
        }
    }
}
```

---

## La ricezione delle transazioni

Un messaggio può essere prodotto da un client qualsiasi, e la sua decodifica può quindi fallire. Una transazione decodificata viene aggiunta alla mempool del nodo:

```rust
fn receive_transaction(&mut self, data: &[u8]) {
    let Ok(transaction) = serde_json::from_slice::<Transaction>(data) else {
        warn!("Received a transaction that cannot be decoded");
        return;
    };

    self.known_transactions.insert(transaction.hash);
    self.blockchain.lock().unwrap().add_transaction(transaction);
}
```

---

## Esercizio

- Passare a `start_network` e a `Network::new` la blockchain condivisa;
- Iscrivere il nodo al topic delle transazioni e implementare `announce_transactions`, `publish` e `receive_transaction`, con `ANNOUNCE_INTERVAL` di 100 ms e il topic `rustchain-transactions`;
- Gestire in `handle_event` l'evento `gossipsub::Event::Message`;
- Scrivere un test che avvii due nodi, aggiunga una transazione alla mempool del primo e ne attenda l'arrivo nella mempool del secondo;
- Copiare lo stesso file di genesi su entrambi i nodi, eseguire il comando `send` su uno dei due e osservare i log dell'altro con `RUST_LOG=debug`.

---

## Questioni aperte

I nodi si connettono e si scambiano le transazioni. Restano da affrontare:

- La diffusione dei blocchi prodotti;
- Il recupero dei blocchi da parte di un nodo che si collega in ritardo.
