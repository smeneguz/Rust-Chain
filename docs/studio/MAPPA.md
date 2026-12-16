# Mappa del progetto

`chaincore` è la libreria; `bin` è il pacchetto che produce l'eseguibile `rustchain`.

```mermaid
flowchart LR
    CLI[Console: send] --> TX[Transazione firmata]
    TX --> V[Validazione]
    V --> MP[Mempool]
    MP --> C[Consenso PoA o PoW]
    C --> B[Blocco]
    B --> BC[Blockchain e UTXO]
    BC --> D[chain.jsonl]
    BC <--> N[Rete libp2p]
    N --> V
    B --> H[Header e Merkle proof]
```

La rete scambia sia transazioni sia blocchi; i blocchi ricevuti attraversano i controlli della blockchain e del consenso. Il diagramma riassume il flusso, non rappresenta tutte le chiamate.

| Concetto | Codice | Lettura originale |
|---|---|---|
| Hash e firme intercambiabili | [crypto](../../chaincore/src/crypto.rs) | Sessione 5 |
| Transazioni, input, output | [transaction](../../chaincore/src/transaction.rs) | [Validation](../validation.md) |
| Blocchi, hash, Merkle tree | [block](../../chaincore/src/block.rs) | [Light client](../light-client.md) |
| Catena, UTXO, fork | [blockchain](../../chaincore/src/blockchain.rs) | [Consensus](../consensus.md) |
| Transazioni in attesa | [mempool](../../chaincore/src/mempool.rs) | [Validation](../validation.md) |
| Produzione e motori di consenso | [consensus](../../chaincore/src/consensus.rs) | [Consensus](../consensus.md) |
| Archivio e ripristino | [block_store](../../chaincore/src/blockchain/block_store.rs) | [Node](../node.md) |
| Trasporto, gossip, sincronizzazione | [network](../../chaincore/src/network.rs) | [Network](../network.md) |
| CLI, configurazione e avvio | [main](../../bin/src/main.rs), [run](../../bin/src/commands/run.rs) | [Node](../node.md) |
| Comandi interattivi | [console](../../bin/src/commands/run/console.rs) | [Node](../node.md) |
| Verifica di un pagamento | [payment_proof](../../chaincore/src/network/payment_proof.rs) | [Light client](../light-client.md) |

## Un modo concreto di leggere il codice

Per il primo trasferimento, segui `console::send` → `Blockchain::create_transfer` → `Blockchain::add_transaction` → selezione della mempool nel consenso → creazione del blocco → `Blockchain::add_block` → aggiornamento degli UTXO. Apri i `tests.rs` accanto al componente: mostrano dati di ingresso e comportamento atteso.

Per capire un bug discusso nelle slide, cerca la voce nel [ledger](../ledger.md), poi usa `git log --oneline -- <file>` e `git show <commit>`. I commit intermedi includono intenzionalmente controlli ancora mancanti: sono tappe didattiche.

## Glossario essenziale

| Termine | Nel progetto |
|---|---|
| UTXO | Output non ancora speso, identificato da transazione e indice; il saldo è la somma degli output posseduti. |
| Change | Resto restituito al mittente quando gli input superano importo e fee. |
| Mempool | Insieme delle transazioni accettate ma non ancora confermate. |
| Coinbase | Transazione senza input ordinari, usata per l'allocazione iniziale o la remunerazione prevista dal consenso. |
| Genesis | Primo blocco deterministico, costruito dagli stessi dati su tutti i nodi. |
| PoA | I validatori autorizzati producono a turno secondo l'altezza del blocco. |
| PoW | Il miner cerca un nonce che soddisfi la difficoltà richiesta dall'hash. |
| Fork / reorganization | Rami concorrenti e passaggio al ramo con più lavoro, con annullamento e riapplicazione dello stato. |
| Merkle proof | Hash necessari a verificare l'inclusione di una transazione rispetto alla radice di un blocco. |
| Finality | Quanto si può considerare definitivo un risultato; nella PoW dipende dalla possibilità di una riorganizzazione. |

Per evitare confusione: la chiave del nodo firma transazioni e blocchi, l'identità libp2p identifica la connessione e cambia a ogni avvio, l'identità della genesi serve a costruire lo stesso blocco iniziale.
