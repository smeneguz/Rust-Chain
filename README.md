# RustChain · guida allo studio

Il corso **Blockchain da zero in Rust** di Gian Marco Toso, pronto per lo studio individuale: 20 sessioni, slide in italiano e inglese, esercizi e storia Git completa. [Pagina del corso](https://gianmarcotoso.com/corsi/blockchain-da-zero-in-rust).

**Inizia da [Percorso di studio](docs/studio/PERCORSO.md)** per seguire le lezioni, oppure dal [laboratorio guidato](docs/studio/LABORATORIO.md) per vedere subito la blockchain in funzione.

## Primo avvio

Apri un terminale in questa cartella, quella che contiene questo README e `Cargo.toml`:

```sh
make doctor
make test
make demo
```

Il primo build scarica le dipendenze e può richiedere qualche minuto. `make demo` genera due identità, una genesi comune con **1000 unità per nodo** e una rete Proof of Authority locale. Poi, in due terminali separati aperti qui:

```sh
make nodo-1
```

```sh
make nodo-2
```

Avvia il secondo quando il primo mostra `Listening on`. Attendi la connessione e la produzione di blocchi; digita `balance` in una console. In un terzo terminale, `make indirizzi` mostra il comando `send` da copiare nella console del nodo 1. I dettagli e i risultati attesi sono nel [laboratorio](docs/studio/LABORATORIO.md).

## Requisiti

- Git, Python 3.9 o successivo e Rust tramite rustup. `make` è una comodità: tutti i comandi sono disponibili anche direttamente.
- La repository seleziona **Rust 1.88.0** con `rust-toolchain.toml`. Sul Mac usato per prepararla era già installato; il Rust predefinito 1.85 non è sufficiente per il `Cargo.lock` fornito. L'impostazione vale solo per questa cartella e non cambia il default degli altri progetti.
- Su macOS servono gli strumenti di compilazione di Xcode; se il linker manca: `xcode-select --install`. Su Linux serve una toolchain C; su Windows usa WSL2.
- La prima compilazione richiede accesso a crates.io. Le slide PDF sono già pronte e si leggono offline.

Se rustup è presente ma manca la versione necessaria:

```sh
rustup toolchain install 1.88.0 --profile minimal
```

Se Rust non è installato, usa le [istruzioni ufficiali](https://www.rust-lang.org/tools/install). Non serve aggiornare le dipendenze: i comandi usano `--locked` per mantenere quelle del bundle.

## Orientarsi

| Voglio… | Punto di partenza |
|---|---|
| Seguire il corso in ordine | [Percorso, slide e obiettivi](docs/studio/PERCORSO.md) |
| Eseguire trasferimenti tra nodi | [Laboratorio PoA e PoW](docs/studio/LABORATORIO.md) |
| Capire dove si trova ogni componente | [Mappa del codice e glossario](docs/studio/MAPPA.md) |
| Registrare studio e dubbi | [Progressi](docs/studio/PROGRESSI.md) · [Appunti](docs/studio/APPUNTI.md) |
| Leggere il comportamento attuale | Documentazione originale in [docs/](docs/) |
| Capire perché una scelta è cambiata | [Ledger originale](docs/ledger.md) |

```sh
make help
make lezioni
python3 scripts/corso.py lezione 5
python3 scripts/corso.py worktree 5
```

Quest'ultimo comando crea un ramo e una cartella per la sessione 5, **prima della sua implementazione**. Il progetto principale contiene già tutte le soluzioni. Per le sessioni Rust introduttive e la 7, segui gli esercizi autonomi indicati nel percorso.

## Struttura e provenienza

```text
bin/                 CLI, configurazione, console del nodo
chaincore/           libreria: transazioni, blocchi, consenso, rete
docs/slides/it/      20 lezioni: sorgenti Marp .md e PDF
docs/slides/en/      le stesse 20 lezioni in inglese
docs/studio/         guide aggiunte per lo studio personale
scripts/             strumenti locali Python, senza dipendenze aggiuntive
.studio/             configurazioni, chiavi, catene ed esercizi personali (ignorati da Git)
```

Questo è il ramo `corso`: la soluzione di riferimento del corso con gli strumenti di studio. La mia implementazione, scritta da zero, è nel ramo `main`, con una storia indipendente.

I primi **74 commit**, fino a `c8eb75e`, sono la storia originale del corso; le aggiunte per lo studio sono commit separati successivi. Il ledger cita riferimenti storici (`history-original`, `network`) non inclusi nella storia ricevuta.

Slide e `Cargo.lock` sono invariati. Il codice Rust ha una sola modifica rispetto al corso, in `network/node.rs`: le connessioni in uscita usano una nuova porta sorgente, per consentire la riconnessione dopo un riavvio rapido. Il problema e la verifica sono registrati nel [ledger](docs/ledger.md); `git diff c8eb75e -- chaincore/ bin/` mostra tutte le differenze dal codice originale.

## Comandi utili

```sh
cargo test --workspace --locked
cargo test --locked -p chaincore blockchain::fork_tests
cargo test --locked -p chaincore block::merkle
cargo test --locked -p chaincore network::payment_proof
cargo doc --workspace --no-deps --locked --open
python3 scripts/verifica_laboratorio.py   # oppure: make verifica
make lint
```

`make lint` esegue `rustfmt` e `clippy`: clippy segnala avvisi di stile nel codice originale del corso, lasciato invariato per restare allineato alle slide.

Il comando `verifica_laboratorio.py` verifica due nodi reali in un laboratorio temporaneo e li arresta alla fine. I test Rust possono aprire porte locali.

Verificato il 12 novembre 2026 su macOS arm64 con Rust 1.88.0: **142 test Rust passati**, laboratorio PoA completo passato (trasferimento, prova dal peer, persistenza e riavvio), configurazione PoW verificata e worktree iniziale della sessione 5 compilato. Il 16 dicembre 2026 test e laboratorio sono stati ripetuti con lo stesso esito. Gli altri snapshot storici e i backend alternativi non sono stati verificati singolarmente.

I backend crittografici sono alternativi. Per provarne uno nella libreria:

```sh
cargo test --locked -p chaincore --no-default-features --features legacy
cargo test --locked -p chaincore --no-default-features --features post-quantum
```

Non usare `--all-features`: selezionerebbe più implementazioni con lo stesso nome. La demo usa il backend predefinito (`modern`: SHA3 ed Ed25519). Le configurazioni di un backend non sono intercambiabili con quelle di un altro.
