---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Sessione 9

Il binario e l'identità del nodo

---

## L'identità del nodo

Un nodo che produce blocchi li firma con una coppia di chiavi. Se la coppia viene generata a ogni avvio, l'identità del nodo cambia a ogni riavvio e gli altri nodi non possono riconoscerla.

L'assegnazione di un diritto a un nodo richiede un'identità stabile e nota prima dell'avvio. La coppia di chiavi deve quindi essere generata una sola volta e conservata.

---

## Libreria e binario

Tutto il codice scritto finora appartiene a una **libreria**, che espone tipi e funzioni ma non può essere eseguita: i suoi componenti possono essere avviati solo dai test.

Per avviare un nodo è necessario un programma. In Rust un pacchetto può produrre una libreria e uno o più **binari**, ovvero un eseguibile il cui punto di ingresso è la funzione `main`.

---

## Libreria e binario

La logica della blockchain non dipende dal modo in cui il nodo viene avviato, e resta quindi nella libreria `chaincore`, utilizzabile anche dai test o da altri programmi.

Il binario `rustchain` si occupa di ciò che riguarda il singolo processo: interpretare gli argomenti della riga di comando, leggere e scrivere i file di configurazione, mostrare i messaggi all'utente.

---

## Il workspace

I due pacchetti appartengono allo stesso progetto. Un **workspace** di Cargo permette di gestirli insieme, con un'unica cartella di compilazione e un unico `Cargo.lock`, garantendo che utilizzino le stesse versioni delle dipendenze.

Il workspace si definisce nel file `Cargo.toml` alla radice del progetto:

```toml
[workspace]
resolver = "2"
members = [
    "chaincore",
    "bin"
]
```

---

## Il pacchetto del binario

Il pacchetto si crea con `cargo new bin --name rustchain`. Il nome della cartella è `bin`, mentre il nome del pacchetto, e quindi dell'eseguibile, è `rustchain`.

Per utilizzare la libreria, il binario la dichiara come dipendenza indicandone il percorso:

```toml
[package]
name = "rustchain"
version = "0.1.0"
edition = "2021"

[dependencies]
chaincore = { path = "../chaincore" }
```

---

## Le dipendenze del binario

Le funzionalità del binario richiedono alcune librerie esterne:

| Dipendenza           | Utilizzo                                                 |
| -------------------- | -------------------------------------------------------- |
| `clap`               | Interpretare gli argomenti della riga di comando         |
| `serde`              | Convertire i dati di un file in struct Rust              |
| `serde_json`         | Leggere e scrivere il formato JSON                       |
| `hex`                | Rappresentare le chiavi come testo                       |
| `log`, `env_logger`  | Emettere e mostrare i messaggi di log                    |

---

## I comandi del nodo

Il programma deve svolgere operazioni diverse, ciascuna con i propri parametri:

```bash
rustchain generate-keypair
rustchain create-config nodo-1
rustchain run nodo-1
```

La funzione `std::env::args` fornisce gli argomenti come semplici stringhe, che andrebbero riconosciute e controllate manualmente. La libreria `clap` ricava invece l'interfaccia a partire dalle definizioni dei tipi Rust, e genera automaticamente i controlli, gli errori e il testo di aiuto.

---

## La definizione dei comandi

```rust
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    GenerateKeypair(generate_keypair::Args),
    CreateConfig(create_config::Args),
    Run(run::Args),
}
```

La macro `Parser` rende `Cli` il punto di partenza dell'interpretazione degli argomenti. Con `Subcommand` ogni variante dell'enum diventa un comando, il cui nome viene ricavato da quello della variante: `CreateConfig` diventa `create-config`.

---

## Gli argomenti di un comando

Ogni comando definisce i propri argomenti in una struct:

```rust
#[derive(Parser, Debug)]
#[command()]
pub struct Args {
    /// The output directory of the node's configuration files
    #[arg()]
    pub directory: String,
}
```

L'attributo `#[arg()]` dichiara un argomento posizionale, obbligatorio perché il tipo non è un `Option`. Il commento `///` diventa la descrizione mostrata dall'opzione `--help`.

---

## Il punto di ingresso

```rust
fn main() {
    env_logger::init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::GenerateKeypair(args) => {
            generate_keypair::exec(args);
        }
        Commands::CreateConfig(args) => {
            create_config::exec(args);
        }
        Commands::Run(args) => {
            run::exec(args);
        }
    }
}
```

---

## Il punto di ingresso

Le macro della libreria `log`, come `info!` o `debug!`, si limitano a emettere i messaggi. La chiamata a `env_logger::init` installa il componente che li mostra, filtrandoli in base alla variabile d'ambiente `RUST_LOG`.

Il metodo `Cli::parse` interpreta gli argomenti: se non sono validi, mostra un errore e termina il programma. Il blocco `match` richiama quindi la funzione `exec` del comando richiesto.

---

## L'organizzazione dei comandi

Ogni comando occupa un modulo separato, che espone la struct `Args` e la funzione `exec`. L'aggiunta di un comando non richiede quindi di modificare quelli esistenti:

```
bin/src/
├── main.rs
├── commands.rs
└── commands/
    ├── create_config.rs
    ├── generate_keypair.rs
    └── run.rs
```

---

## Il comando `generate-keypair`

Il comando più semplice genera una coppia di chiavi e la mostra. Le chiavi sono sequenze di byte, e vengono codificate in esadecimale per poter essere stampate.

---

## Il comando `generate-keypair`

```rust
pub fn exec(_args: &Args) {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    println!(
        "Current crypto backend: {}",
        ActiveCryptoBackend::get_name()
    );

    println!(
        "Public Key: {:?}",
        hex::encode(key_pair.public_key.to_bytes())
    );
    println!(
        "Private Key: {:?}",
        hex::encode(key_pair.private_key.to_bytes())
    );
}
```

---

## Esercizio

- Trasformare il progetto in un workspace, creare il pacchetto `rustchain` e aggiungere le dipendenze;
- Definire `Cli` e `Commands`, e implementare il comando `generate-keypair`;
- Eseguire il comando con `cargo run -- generate-keypair`: gli argomenti che seguono `--` vengono passati al programma e non a `cargo`.

```bash
cargo add -p rustchain clap --features derive
cargo add -p rustchain serde --features derive
cargo add -p rustchain serde_json hex log env_logger
```

---

## La configurazione del nodo

Le informazioni proprie di un singolo nodo sono conservate nel file `config.json`:

```json
{
	"host": "127.0.0.1",
	"nodes": ["127.0.0.1:23101"],
	"port": 23101,
	"node_identity": {
		"public": "8693115e...",
		"private": "f5da2c2a..."
	}
}
```

I campi `host`, `port` e `nodes` descrivono la posizione del nodo nella rete. Il campo `node_identity` contiene la coppia di chiavi, codificata in esadecimale perché il formato JSON non rappresenta dati binari.

---

## Il comando `create-config`

Il comando prepara la directory di un nodo: la crea, genera la coppia di chiavi e scrive i file di configurazione a partire da un modello.

La presenza di una directory con lo stesso nome interrompe l'operazione, per non sovrascrivere un'identità esistente.

---

## Il comando `create-config`

```rust
pub fn exec(args: &Args) {
    let output_path = Path::new(&args.directory);

    if Path::exists(&output_path) {
        println!("Output directory already exists!");
        return;
    }

    if let Err(error) = fs::create_dir(&output_path) {
        println!("Unable to create specified output directory!");
        debug!("{:?}", error);
    };

    let key_pair = ActiveCryptoBackend::generate_keypair();

    for template in [TemplateType::Config, TemplateType::Genesis] {
        template.save(output_path, &key_pair);
    }
}
```

---

## I modelli dei file

I file di configurazione vengono creati a partire da un modello. Il contenuto del modello predefinito viene incluso nell'eseguibile dalla macro `include_str!`, in modo che il programma funzioni senza file esterni. Una cartella `templates` permette comunque di sostituirlo:

```rust
pub fn fallback(&self) -> String {
    match self {
        TemplateType::Config => include_str!("../../defaults/config.json").to_string(),
        TemplateType::Genesis => include_str!("../../defaults/genesis.json").to_string(),
    }
}

fn load(&self) -> String {
    fs::read_to_string(self.path()).unwrap_or_else(|_| self.fallback())
}
```

---

## La generazione dell'identità

La coppia di chiavi viene generata una sola volta, alla creazione della configurazione. Il modello contiene campi vuoti da valorizzare: il tipo `Value` di `serde_json` rappresenta un documento JSON qualsiasi, e permette di modificarne un campo senza definire una struct per l'intero file.

---

## La generazione dell'identità

```rust
fn identity_json(key_pair: &KeyPair) -> Value {
    json!({
        "public": hex::encode(key_pair.public_key.to_bytes()),
        "private": hex::encode(key_pair.private_key.to_bytes()),
    })
}

pub fn with_identity(template: &str, key_pair: &KeyPair) -> String {
    let mut config: Value = serde_json::from_str(template).expect("Invalid config template");

    config["node_identity"] = identity_json(key_pair);

    serde_json::to_string_pretty(&config).expect("Unable to serialize the configuration")
}
```

---

## La scrittura del file

Un errore di scrittura non deve interrompere il programma con un panic. Il messaggio per l'utente viene stampato, mentre il dettaglio dell'errore è disponibile nei log di debug.

---

## La scrittura del file

```rust
fn write_file(path: &Path, content: &str) {
    match fs::File::create(path) {
        Ok(mut file) => {
            if let Err(error) = file.write(content.as_bytes()) {
                println!(
                    "Unable to write inside the {} file!",
                    path.to_str().unwrap()
                );
                debug!("{:?}", error);
            }
        }
        Err(error) => {
            println!("Unable to create the {} file!", path.to_str().unwrap());
            debug!("{:?}", error);
        }
    }
}
```

---

## Esercizio

Implementare il comando `create-config`, che riceve il nome di una directory, la crea e vi scrive un file `config.json` contenente una nuova coppia di chiavi.

Eseguire il comando due volte con lo stesso nome e verificare che la seconda esecuzione non modifichi il file.

---

## La lettura della configurazione

All'avvio il nodo deve leggere il file `config.json`. La macro `Deserialize` di `serde` genera il codice che costruisce la struct a partire dai dati, e `serde_json` fornisce il formato JSON:

```rust
#[derive(Deserialize)]
pub struct Config {
    pub port: u16,
    pub host: String,
    pub nodes: Vec<String>,
    pub node_identity: NodeIdentity,
}
```

---

## La lettura della configurazione

```rust
impl Config {
    pub fn from_file(filename: &str) -> Result<Config, Box<dyn Error>> {
        let content = read_to_string(&filename)?;

        let config: Config = serde_json::from_str(&content)?;

        Ok(config)
    }
}
```

Il tipo `Box<dyn Error>` permette di propagare con `?` errori di tipo diverso, come quelli di lettura del file e di analisi del JSON.

---

## La lettura dell'identità

All'avvio il nodo deve ricostruire la coppia di chiavi, convertendo il contenuto del file nei tipi utilizzati dal consenso:

```rust
#[derive(Deserialize)]
pub struct NodeIdentity {
    pub public: String,
    pub private: String,
}

impl NodeIdentity {
    pub fn key_pair(&self) -> Result<KeyPair, Box<dyn Error>> {
        Ok(KeyPair {
            public_key: parse_public_key(&self.public)?,
            private_key: parse_private_key(&self.private)?,
        })
    }
}
```

---

## La conversione delle chiavi

Il file può essere modificato manualmente e contenere valori non validi. La conversione deve quindi controllare sia la codifica esadecimale sia la lunghezza della chiave, e restituire un errore in caso contrario:

```rust
pub fn parse_public_key(value: &str) -> Result<PublicKey, Box<dyn Error>> {
    let bytes: <PublicKey as CryptoKey>::Bytes = hex::decode(value)?
        .try_into()
        .map_err(|_| "Invalid public key length")?;

    Ok(PublicKey::from_bytes(&bytes))
}
```

---

## L'identità nel consenso

L'algoritmo di consenso non deve più generare la coppia di chiavi, ma riceverla dal nodo. L'autore dei blocchi resta così lo stesso tra un riavvio e l'altro:

```rust
pub fn new(author: KeyPair, step_duration: Duration) -> Self {
    Self {
        author,
        step_duration,
    }
}
```

---

## Esercizio

- Definire la struct `Config`, che legge il file `config.json`, e implementare il metodo `key_pair`;
- Far ricevere a `DummyConsensus` la coppia di chiavi come parametro;
- Scrivere un test che legga un'identità generata da `create-config` e la utilizzi per firmare e verificare un messaggio.

---

## Questioni aperte

Il nodo è un programma con una propria identità, conservata nella configurazione. Restano da affrontare:

- Un blocco di genesi identico su tutti i nodi;
- L'avvio del nodo a partire dai propri file di configurazione.
