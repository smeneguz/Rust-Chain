# Percorso di studio

Il [programma ufficiale](https://gianmarcotoso.com/corsi/blockchain-da-zero-in-rust) comprende 20 moduli da 4 ore (80 ore in aula). Per lo studio individuale usa gli obiettivi come criterio, senza forzarti a rispettare quei tempi. Le slide e gli esercizi originali sono già nel bundle, in italiano e inglese. Non sono presenti registrazioni video.

## Come affrontare una sessione

1. Apri il PDF italiano dalla tabella; usa il Markdown per cercare e copiare frammenti.
2. Leggi gli esercizi nelle slide prima di consultare la soluzione finale.
3. Per le sessioni di progetto, crea un worktree al punto di partenza e implementa un passo alla volta.
4. Esegui i test disponibili, osserva il diff della soluzione e rispondi alla domanda di ripasso.
5. Aggiorna [PROGRESSI.md](PROGRESSI.md) e scrivi ciò che ti ha bloccato in [APPUNTI.md](APPUNTI.md).

Il progetto aperto normalmente contiene già **la soluzione finale**. I riferimenti Git sotto sono una mappatura di studio ricostruita dai commit e dalle slide, non tag ufficiali dell’autore. Le sessioni 1–4 e 7 usano esercizi Rust separati e non hanno un intervallo dedicato nel progetto.

## Indice completo

| # | Sessione | Materiali | Commit iniziale → finale |
|---|---|---|---|
| 01 | Introduzione a Rust | [PDF IT](../slides/it/sessione-1.pdf) · [MD IT](../slides/it/sessione-1.md) · [PDF EN](../slides/en/session-1.pdf) · [MD EN](../slides/en/session-1.md) | Esercizi autonomi |
| 02 | Ownership e strutture dati | [PDF IT](../slides/it/sessione-2.pdf) · [MD IT](../slides/it/sessione-2.md) · [PDF EN](../slides/en/session-2.pdf) · [MD EN](../slides/en/session-2.md) | Esercizi autonomi |
| 03 | Enum, moduli e collezioni | [PDF IT](../slides/it/sessione-3.pdf) · [MD IT](../slides/it/sessione-3.md) · [PDF EN](../slides/en/session-3.pdf) · [MD EN](../slides/en/session-3.md) | Esercizi autonomi |
| 04 | Errori, generics, trait e lifetime | [PDF IT](../slides/it/sessione-4.pdf) · [MD IT](../slides/it/sessione-4.md) · [PDF EN](../slides/en/session-4.pdf) · [MD EN](../slides/en/session-4.md) | Esercizi autonomi |
| 05 | Crittografia e transazioni | [PDF IT](../slides/it/sessione-5.pdf) · [MD IT](../slides/it/sessione-5.md) · [PDF EN](../slides/en/session-5.pdf) · [MD EN](../slides/en/session-5.md) | `27aeac5` → `07bdb14` |
| 06 | Blocchi, mempool e creazione dei blocchi | [PDF IT](../slides/it/sessione-6.pdf) · [MD IT](../slides/it/sessione-6.md) · [PDF EN](../slides/en/session-6.pdf) · [MD EN](../slides/en/session-6.md) | `07bdb14` → `cae44c6` |
| 07 | Parallelizzazione e Programmazione Asincrona in Rust | [PDF IT](../slides/it/sessione-7.pdf) · [MD IT](../slides/it/sessione-7.md) · [PDF EN](../slides/en/session-7.pdf) · [MD EN](../slides/en/session-7.md) | Esercizi autonomi |
| 08 | Il consenso | [PDF IT](../slides/it/sessione-8.pdf) · [MD IT](../slides/it/sessione-8.md) · [PDF EN](../slides/en/session-8.pdf) · [MD EN](../slides/en/session-8.md) | `0de5de6` → `8d235dc` |
| 09 | Il binario e l'identità del nodo | [PDF IT](../slides/it/sessione-9.pdf) · [MD IT](../slides/it/sessione-9.md) · [PDF EN](../slides/en/session-9.pdf) · [MD EN](../slides/en/session-9.md) | `8d235dc` → `69837c2` |
| 10 | La genesi e la Proof of Authority | [PDF IT](../slides/it/sessione-10.pdf) · [MD IT](../slides/it/sessione-10.md) · [PDF EN](../slides/en/session-10.pdf) · [MD EN](../slides/en/session-10.md) | `69837c2` → `425331a` |
| 11 | Il saldo, i trasferimenti e la console | [PDF IT](../slides/it/sessione-11.pdf) · [MD IT](../slides/it/sessione-11.md) · [PDF EN](../slides/en/session-11.pdf) · [MD EN](../slides/en/session-11.md) | `425331a` → `2671fd4` |
| 12 | L'invio delle transazioni e la remunerazione dei validatori | [PDF IT](../slides/it/sessione-12.pdf) · [MD IT](../slides/it/sessione-12.md) · [PDF EN](../slides/en/session-12.pdf) · [MD EN](../slides/en/session-12.md) | `2671fd4` → `a24501e` |
| 13 | La persistenza | [PDF IT](../slides/it/sessione-13.pdf) · [MD IT](../slides/it/sessione-13.md) · [PDF EN](../slides/en/session-13.pdf) · [MD EN](../slides/en/session-13.md) | `a24501e` → `4d40845` |
| 14 | La rete: libp2p, la connessione e le transazioni | [PDF IT](../slides/it/sessione-14.pdf) · [MD IT](../slides/it/sessione-14.md) · [PDF EN](../slides/en/session-14.pdf) · [MD EN](../slides/en/session-14.md) | `4d40845` → `ceda405` |
| 15 | La rete: i blocchi e la sincronizzazione | [PDF IT](../slides/it/sessione-15.pdf) · [MD IT](../slides/it/sessione-15.md) · [PDF EN](../slides/en/session-15.pdf) · [MD EN](../slides/en/session-15.md) | `ceda405` → `a436c09` |
| 16 | Gli attacchi alle transazioni | [PDF IT](../slides/it/sessione-16.pdf) · [MD IT](../slides/it/sessione-16.md) · [PDF EN](../slides/en/session-16.pdf) · [MD EN](../slides/en/session-16.md) | `a436c09` → `2822da1` |
| 17 | Gli attacchi ai blocchi | [PDF IT](../slides/it/sessione-17.pdf) · [MD IT](../slides/it/sessione-17.md) · [PDF EN](../slides/en/session-17.pdf) · [MD EN](../slides/en/session-17.md) | `2822da1` → `7c75c36` |
| 18 | La Proof of Work | [PDF IT](../slides/it/sessione-18.pdf) · [MD IT](../slides/it/sessione-18.md) · [PDF EN](../slides/en/session-18.pdf) · [MD EN](../slides/en/session-18.md) | `7c75c36` → `0fbadc0` |
| 19 | I fork e la scelta della catena | [PDF IT](../slides/it/sessione-19.pdf) · [MD IT](../slides/it/sessione-19.md) · [PDF EN](../slides/en/session-19.pdf) · [MD EN](../slides/en/session-19.md) | `0fbadc0` → `60224e5` |
| 20 | Gli alberi di Merkle e il client leggero | [PDF IT](../slides/it/sessione-20.pdf) · [MD IT](../slides/it/sessione-20.md) · [PDF EN](../slides/en/session-20.pdf) · [MD EN](../slides/en/session-20.md) | `60224e5` → `c8eb75e` |

## Esercitarsi lungo la storia Git

Dalla radice `rustchain/`:

```sh
python3 scripts/corso.py lezione 5
python3 scripts/corso.py worktree 5
cd .studio/esercizi/sessione-05-inizio
cargo +1.88.0 test --workspace --locked
```

Il comando crea una cartella e un ramo dedicato; puoi modificare e salvare lì il tuo esercizio. Non cambia il ramo `studio` né sovrascrive cartelle esistenti. I vecchi commit non contengono la guida e il file di toolchain aggiunti ora: usa esplicitamente `+1.88.0`. La compatibilità dei singoli snapshot storici non è stata verificata tutta; possono emergere differenze nelle dipendenze o nelle API.

Per leggere la soluzione dal progetto principale:

```sh
git log --reverse --oneline 27aeac5..07bdb14
git diff 27aeac5 07bdb14 -- chaincore/
python3 scripts/corso.py worktree 5 --fase fine
git worktree list
```

Le slide esistono anche nei primi commit: la loro presenza non significa che quel codice implementi già tutto il corso. Non riutilizzare `chain.jsonl` e configurazioni fra versioni della blockchain: regole, firme e hash cambiano durante il percorso.

Per le sessioni 1–4 e 7 puoi creare un progetto autonomo dentro `.studio/`:

```sh
mkdir -p .studio/rust-base/src
printf '[package]\nname = "rust-base"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n' > .studio/rust-base/Cargo.toml
printf 'fn main() { println!("Ciao, Rust!"); }\n' > .studio/rust-base/src/main.rs
cargo run --manifest-path .studio/rust-base/Cargo.toml
```

Esegui questi comandi una sola volta, quando la cartella è vuota. La sezione `[workspace]` rende il laboratorio indipendente dal workspace del corso.

## Obiettivi e domande di ripasso

### 01 · Introduzione a Rust

Scrivi una funzione che calcoli il resto di un pagamento e prova valori diversi.

**Da saper spiegare:** Qual è la differenza tra espressione e istruzione?

### 02 · Ownership e strutture dati

Crea una struct Wallet e una funzione che ne legga il nome senza prenderne possesso.

**Da saper spiegare:** Quando servono &T e &mut T?

### 03 · Enum, moduli e collezioni

Modella un comando con un enum e conta le occorrenze di parole in una HashMap.

**Da saper spiegare:** Come rende esaustivo un comando il pattern matching?

### 04 · Errori, generics, trait e lifetime

Definisci un trait e due implementazioni; propaga un errore con Result e ?.

**Da saper spiegare:** Che cosa garantisce un lifetime e che cosa non fa?

### 05 · Crittografia e transazioni

Implementa hash, firme e transazioni seguendo gli esercizi delle slide.

**Da saper spiegare:** Perché un hash non equivale a una firma?

**Codice finale:** [chaincore/src/crypto.rs](../../chaincore/src/crypto.rs) · [chaincore/src/transaction.rs](../../chaincore/src/transaction.rs)

### 06 · Blocchi, mempool e creazione dei blocchi

Segui un output dalla creazione alla spesa; prova blocchi ricevuti fuori ordine.

**Da saper spiegare:** Perché la mempool non coincide con lo stato confermato?

**Codice finale:** [chaincore/src/block.rs](../../chaincore/src/block.rs) · [chaincore/src/blockchain.rs](../../chaincore/src/blockchain.rs) · [chaincore/src/mempool.rs](../../chaincore/src/mempool.rs)

### 07 · Parallelizzazione e Programmazione Asincrona in Rust

In un progetto separato, condividi un contatore con Arc<Mutex<_>> e poi prova un task Tokio.

**Da saper spiegare:** Perché bloccare un thread e attendere un future sono operazioni diverse?

**Codice finale:** [chaincore/src/consensus.rs](../../chaincore/src/consensus.rs) · [chaincore/src/network.rs](../../chaincore/src/network.rs)

### 08 · Il consenso

Implementa il consenso dummy e il ciclo di produzione; osserva il lock della catena.

**Da saper spiegare:** Quali responsabilità appartengono al motore e quali al ciclo comune?

**Codice finale:** [chaincore/src/consensus.rs](../../chaincore/src/consensus.rs) · [chaincore/src/consensus/consensus_algorithm.rs](../../chaincore/src/consensus/consensus_algorithm.rs)

### 09 · Il binario e l'identità del nodo

Genera una configurazione e ricostruisci la stessa identità al riavvio.

**Da saper spiegare:** Perché la chiave del nodo deve sopravvivere al processo?

**Codice finale:** [bin/src/main.rs](../../bin/src/main.rs) · [bin/src/commands/create_config.rs](../../bin/src/commands/create_config.rs) · [bin/src/config/config.rs](../../bin/src/config/config.rs)

### 10 · La genesi e la Proof of Authority

Crea una genesi identica per due nodi e ricava il validatore atteso a ogni altezza.

**Da saper spiegare:** Che cosa succede se due nodi ordinano diversamente i validatori?

**Codice finale:** [bin/src/config/genesis.rs](../../bin/src/config/genesis.rs) · [chaincore/src/consensus/proof_of_authority.rs](../../chaincore/src/consensus/proof_of_authority.rs)

### 11 · Il saldo, i trasferimenti e la console

Calcola saldo, input selezionati e resto di un trasferimento prima di eseguirlo.

**Da saper spiegare:** Perché un UTXO va speso interamente?

**Codice finale:** [chaincore/src/blockchain/utxo_set.rs](../../chaincore/src/blockchain/utxo_set.rs) · [bin/src/commands/run/console.rs](../../bin/src/commands/run/console.rs)

### 12 · L'invio delle transazioni e la remunerazione dei validatori

Invia un trasferimento e prova a riutilizzare subito lo stesso input; verifica le fee.

**Da saper spiegare:** Perché due coinbase con gli stessi importi devono avere hash distinti?

**Codice finale:** [chaincore/src/mempool.rs](../../chaincore/src/mempool.rs) · [chaincore/src/transaction.rs](../../chaincore/src/transaction.rs) · [bin/src/commands/run/console.rs](../../bin/src/commands/run/console.rs)

### 13 · La persistenza

Ferma e riavvia un nodo; in una copia del laboratorio prova una riga finale incompleta.

**Da saper spiegare:** Perché saldo e mempool hanno esigenze di persistenza diverse?

**Codice finale:** [chaincore/src/blockchain/block_store.rs](../../chaincore/src/blockchain/block_store.rs)

### 14 · La rete: libp2p, la connessione e le transazioni

Collega due nodi e osserva la propagazione di una transazione.

**Da saper spiegare:** In cosa differiscono identità libp2p e identità che firma i blocchi?

**Codice finale:** [chaincore/src/network/swarm.rs](../../chaincore/src/network/swarm.rs) · [chaincore/src/network/node.rs](../../chaincore/src/network/node.rs)

### 15 · La rete: i blocchi e la sincronizzazione

Avvia un secondo nodo in ritardo e controlla che recuperi i blocchi mancanti.

**Da saper spiegare:** Perché un validatore deve sincronizzarsi prima di produrre?

**Codice finale:** [chaincore/src/network/node.rs](../../chaincore/src/network/node.rs) · [bin/src/commands/run.rs](../../bin/src/commands/run.rs)

### 16 · Gli attacchi alle transazioni

Riproduci con un test un output alterato e verifica dove viene rifiutato.

**Da saper spiegare:** Quali dati deve coprire la firma per impedire di cambiare destinatario?

**Codice finale:** [chaincore/src/blockchain.rs](../../chaincore/src/blockchain.rs) · [chaincore/src/transaction/transaction_input.rs](../../chaincore/src/transaction/transaction_input.rs) · [chaincore/src/blockchain/totals.rs](../../chaincore/src/blockchain/totals.rs)

### 17 · Gli attacchi ai blocchi

Esamina i test su firma del blocco, turno del validatore e ricompensa eccessiva.

**Da saper spiegare:** Perché i blocchi ricevuti devono passare le stesse regole di quelli prodotti?

**Codice finale:** [chaincore/src/block.rs](../../chaincore/src/block.rs) · [chaincore/src/blockchain.rs](../../chaincore/src/blockchain.rs) · [chaincore/src/consensus/proof_of_authority.rs](../../chaincore/src/consensus/proof_of_authority.rs)

### 18 · La Proof of Work

Prova il laboratorio PoW in una directory distinta e osserva nonce, reward e difficoltà.

**Da saper spiegare:** Perché il mining procede in passi brevi e come si regola la difficoltà?

**Codice finale:** [chaincore/src/consensus/proof_of_work.rs](../../chaincore/src/consensus/proof_of_work.rs)

### 19 · I fork e la scelta della catena

Segui il test stays_on_a_shorter_chain_with_more_work e ricostruisci il rollback degli UTXO.

**Da saper spiegare:** Perché conta il lavoro cumulativo invece del numero di blocchi?

**Codice finale:** [chaincore/src/blockchain/fork_tests.rs](../../chaincore/src/blockchain/fork_tests.rs) · [chaincore/src/blockchain.rs](../../chaincore/src/blockchain.rs)

### 20 · Gli alberi di Merkle e il client leggero

Dopo un trasferimento, chiedi verify al peer e segui il controllo della Merkle proof.

**Da saper spiegare:** Che cosa prova una Merkle proof e quali assunzioni restano sul peer?

**Codice finale:** [chaincore/src/block/merkle.rs](../../chaincore/src/block/merkle.rs) · [chaincore/src/block/block_header.rs](../../chaincore/src/block/block_header.rs) · [chaincore/src/network/payment_proof.rs](../../chaincore/src/network/payment_proof.rs)

