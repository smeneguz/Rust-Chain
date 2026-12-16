# Laboratorio locale

Esegui i comandi shell dalla radice `rustchain/`. I comandi `balance`, `send` e `verify` vanno invece digitati **nella console di un nodo già avviato**. Per fermarlo usa `Ctrl+C`; chiudere lo standard input non termina il nodo.

## 1. Preparare due nodi

```sh
make demo
```

Il comando compila il binario e prepara `.studio/demo/nodo-1/` e `nodo-2/`. Ogni nodo ha la sua identità in `config.json`, ma entrambi ricevono lo stesso `genesis.json`: due validatori PoA, 1000 unità a testa, intervallo dei blocchi di 2 secondi, porte 23101 e 23102 su `127.0.0.1`. Entrambi conoscono l'indirizzo dell'altro.

Le chiavi private rimangono nell'area `.studio/`, ignorata da Git. `make indirizzi` stampa soltanto le chiavi pubbliche. Una seconda esecuzione di `make demo` si ferma senza sovrascrivere il laboratorio: per continuare basta riavviare i nodi.

Il comando originale `cargo run --locked -- create-config <directory>` crea invece una genesi con consenso dummy e **saldo zero**. È utile per la sessione 9, ma non basta per sperimentare i trasferimenti. Il nostro preparatore configura esplicitamente fondi e consenso.

## 2. Avviare e trasferire

Terminale A: `make nodo-1`. Quando compare `Listening on`, avvia `make nodo-2` nel terminale B e attendi che entrambi ricevano blocchi. Può comparire un errore di connessione iniziale finché il secondo nodo non è avviato; il secondo chiama il primo e stabilisce la connessione. Il timeout di sincronizzazione iniziale è 5 secondi. I nodi chiamano i peer soltanto all'avvio: se entrambi partono esattamente insieme prima che l'altro sia in ascolto, riavvia il secondo.

Nelle due console:

```text
balance
```

Su un laboratorio nuovo il risultato è `1000`. In un terzo terminale:

```sh
make indirizzi
```

Copia il comando suggerito **nella console A**. Ha questa forma (sostituisci il segnaposto):

```text
send <chiave-pubblica-nodo-2> 100 1
```

Il nodo restituisce `Transaction <hash> added to the mempool`. Conserva l'hash. Attendi l'inclusione in un blocco e la sua ricezione da parte del peer, poi controlla `balance` nelle due console:

- Se il nodo 1 produce il blocco: saldi **900 e 1100**; la fee torna al mittente come compenso del validatore.
- Se il nodo 2 produce il blocco: saldi **899 e 1101**; la fee va al destinatario in quanto validatore.
- La somma rimane **2000**: in questa PoA le ricompense provengono dalle fee.

Un comando può entrare in mempool prima che il saldo cambi. Due tentativi che spendono lo stesso output prima della conferma possono causare il rifiuto del secondo.

## 3. Verificare il pagamento

Nella console B, sostituendo il segnaposto con l'hash restituito da `send`:

```text
verify <hash-transazione>
```

Il nodo chiede al peer intestazioni e prova di inclusione. Dopo la propagazione deve rispondere `Payment confirmed, … confirmations`. `Payment not found` può indicare che il peer non ha ancora incluso la transazione; `No peer available` indica che non c'è una connessione disponibile.

Leggi i [limiti del light client](../light-client.md): questa verifica non esegue la validazione completa di tutte le transazioni della catena del peer.

## 4. Riavvio e persistenza

Ferma il nodo 2 con `Ctrl+C`, quindi riavvialo con `make nodo-2`. `chain.jsonl` viene riletto e il nodo recupera i blocchi mancanti dal peer. Il saldo deve essere mantenuto.

Con due validatori PoA la catena si ferma quando tocca al validatore assente: è un comportamento utile da studiare nella sessione 17. La mempool non è persistita. Non modificare la genesi di un laboratorio già usato: per regole diverse crea una nuova directory.

## 5. Provare Proof of Work

Ferma i nodi PoA oppure scegli altre porte. Per tenere i due esperimenti separati:

```sh
python3 scripts/corso.py demo-init --consenso pow --lab pow --porta 23201
python3 scripts/corso.py nodo 1 --lab pow
# In un secondo terminale:
python3 scripts/corso.py nodo 2 --lab pow
# In un terzo terminale:
python3 scripts/corso.py indirizzi --lab pow
```

Entrambi minano, con difficoltà iniziale 12 bit, ricompensa di 50, obiettivo di 2 secondi e aggiornamento della difficoltà ogni 10 blocchi. L'intervallo è un obiettivo, non una garanzia: dipende dalla macchina e dalla regolazione. I saldi crescono con le ricompense; i risultati numerici della demo PoA non si applicano. Il mining usa CPU finché il processo rimane aperto.

Per osservare un nodo che verifica senza minare, ferma il nodo 2 e imposta `"mining": false` nel suo `config.json`, poi riavvialo. Questa opzione riguarda il motore PoW.

## Problemi frequenti

| Sintomo | Cosa controllare |
|---|---|
| Rust troppo vecchio | Esegui i comandi dentro `rustchain/`; `rustc --version` deve mostrare 1.88.0. Nei worktree storici usa `cargo +1.88.0`. |
| La demo esiste già | Avvia i nodi esistenti, oppure crea `demo-init --lab prova-2 --porta 23301`. |
| Porta occupata | Ferma il processo precedente o usa una nuova coppia di porte con `--porta`. |
| Niente blocchi PoA | Devono essere avviati entrambi i validatori e avere la stessa genesi. |
| Saldo zero | Potresti aver usato il `create-config` originale o una configurazione diversa dalla demo. |
| Trasferimento rifiutato | Controlla fondi, fee, chiave destinataria e input già impegnati in mempool. |
| Catena rifiutata al riavvio | Verifica che genesi e versione del codice non siano cambiate. Conserva i dati e riparti in un laboratorio nuovo. |
| Comando non riconosciuto | `make` e `python3` sono comandi shell; `balance`, `send`, `verify` sono comandi della console del nodo. |

## Verifica automatica

```sh
python3 scripts/verifica_laboratorio.py
```

Prepara un laboratorio isolato su porte libere, avvia due processi, controlla trasferimento, saldi, prova dal peer e riavvio del secondo nodo. Ferma i processi e rimuove solo i dati temporanei che ha creato. Non modifica `.studio/demo/`.
