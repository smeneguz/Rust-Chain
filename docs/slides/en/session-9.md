---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 9

The binary and the node identity

---

## The node identity

A node that produces blocks signs them with a key pair. If the pair is generated at every startup, the node identity changes at every restart and the other nodes cannot recognize it.

Assigning a right to a node requires an identity that is stable and known before startup. The key pair must therefore be generated only once and stored.

---

## Library and binary

All the code written so far belongs to a **library**, which exposes types and functions but cannot be executed: its components can only be started by the tests.

Starting a node requires a program. In Rust a package can produce a library and one or more **binaries**, that is, an executable whose entry point is the `main` function.

---

## Library and binary

The blockchain logic does not depend on how the node is started, and therefore stays in the `chaincore` library, which can also be used by tests or other programs.

The `rustchain` binary handles what concerns the individual process: parsing command-line arguments, reading and writing configuration files, showing messages to the user.

---

## The workspace

The two packages belong to the same project. A Cargo **workspace** allows them to be managed together, with a single build folder and a single `Cargo.lock`, guaranteeing that they use the same dependency versions.

The workspace is defined in the `Cargo.toml` file at the project root:

```toml
[workspace]
resolver = "2"
members = [
    "chaincore",
    "bin"
]
```

---

## The binary package

The package is created with `cargo new bin --name rustchain`. The folder name is `bin`, while the name of the package, and therefore of the executable, is `rustchain`.

To use the library, the binary declares it as a dependency, specifying its path:

```toml
[package]
name = "rustchain"
version = "0.1.0"
edition = "2021"

[dependencies]
chaincore = { path = "../chaincore" }
```

---

## The dependencies of the binary

The features of the binary require some external libraries:

| Dependency           | Use                                                      |
| -------------------- | -------------------------------------------------------- |
| `clap`               | Parsing command-line arguments                           |
| `serde`              | Converting the data of a file into Rust structs          |
| `serde_json`         | Reading and writing the JSON format                      |
| `hex`                | Representing keys as text                                |
| `log`, `env_logger`  | Emitting and showing log messages                        |

---

## The node commands

The program must perform different operations, each with its own parameters:

```bash
rustchain generate-keypair
rustchain create-config nodo-1
rustchain run nodo-1
```

The `std::env::args` function provides the arguments as plain strings, which would have to be recognized and checked manually. The `clap` library instead derives the interface from the definitions of the Rust types, and automatically generates the checks, the errors and the help text.

---

## Defining the commands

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

The `Parser` macro makes `Cli` the starting point of argument parsing. With `Subcommand` each variant of the enum becomes a command, whose name is derived from that of the variant: `CreateConfig` becomes `create-config`.

---

## The arguments of a command

Each command defines its arguments in a struct:

```rust
#[derive(Parser, Debug)]
#[command()]
pub struct Args {
    /// The output directory of the node's configuration files
    #[arg()]
    pub directory: String,
}
```

The `#[arg()]` attribute declares a positional argument, required because the type is not an `Option`. The `///` comment becomes the description shown by the `--help` option.

---

## The entry point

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

## The entry point

The macros of the `log` library, such as `info!` or `debug!`, only emit the messages. The call to `env_logger::init` installs the component that shows them, filtering them according to the `RUST_LOG` environment variable.

The `Cli::parse` method parses the arguments: if they are not valid, it shows an error and terminates the program. The `match` block then calls the `exec` function of the requested command.

---

## Organizing the commands

Each command occupies a separate module, which exposes the `Args` struct and the `exec` function. Adding a command therefore does not require modifying the existing ones:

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

## The `generate-keypair` command

The simplest command generates a key pair and shows it. Keys are byte sequences, and are encoded in hexadecimal so that they can be printed.

---

## The `generate-keypair` command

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

## Exercise

- Turn the project into a workspace, create the `rustchain` package and add the dependencies;
- Define `Cli` and `Commands`, and implement the `generate-keypair` command;
- Run the command with `cargo run -- generate-keypair`: the arguments following `--` are passed to the program and not to `cargo`.

```bash
cargo add -p rustchain clap --features derive
cargo add -p rustchain serde --features derive
cargo add -p rustchain serde_json hex log env_logger
```

---

## The node configuration

The information specific to a single node is stored in the `config.json` file:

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

The `host`, `port` and `nodes` fields describe the position of the node in the network. The `node_identity` field contains the key pair, encoded in hexadecimal because the JSON format does not represent binary data.

---

## The `create-config` command

The command prepares the directory of a node: it creates it, generates the key pair and writes the configuration files from a template.

The presence of a directory with the same name stops the operation, so that an existing identity is not overwritten.

---

## The `create-config` command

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

## File templates

The configuration files are created from a template. The content of the default template is included in the executable by the `include_str!` macro, so that the program works without external files. A `templates` folder nevertheless allows it to be replaced:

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

## Generating the identity

The key pair is generated only once, when the configuration is created. The template contains empty fields to be filled in: the `Value` type of `serde_json` represents any JSON document, and allows one of its fields to be modified without defining a struct for the whole file.

---

## Generating the identity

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

## Writing the file

A write error must not stop the program with a panic. The message for the user is printed, while the error details are available in the debug logs.

---

## Writing the file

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

## Exercise

Implement the `create-config` command, which receives the name of a directory, creates it and writes into it a `config.json` file containing a new key pair.

Run the command twice with the same name and verify that the second run does not modify the file.

---

## Reading the configuration

At startup the node must read the `config.json` file. The `Deserialize` macro of `serde` generates the code that builds the struct from the data, and `serde_json` provides the JSON format:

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

## Reading the configuration

```rust
impl Config {
    pub fn from_file(filename: &str) -> Result<Config, Box<dyn Error>> {
        let content = read_to_string(&filename)?;

        let config: Config = serde_json::from_str(&content)?;

        Ok(config)
    }
}
```

The `Box<dyn Error>` type allows errors of different types, such as those from reading the file and from parsing the JSON, to be propagated with `?`.

---

## Reading the identity

At startup the node must rebuild the key pair, converting the content of the file into the types used by the consensus:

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

## Converting the keys

The file can be modified manually and contain invalid values. The conversion must therefore check both the hexadecimal encoding and the key length, and return an error otherwise:

```rust
pub fn parse_public_key(value: &str) -> Result<PublicKey, Box<dyn Error>> {
    let bytes: <PublicKey as CryptoKey>::Bytes = hex::decode(value)?
        .try_into()
        .map_err(|_| "Invalid public key length")?;

    Ok(PublicKey::from_bytes(&bytes))
}
```

---

## The identity in the consensus

The consensus algorithm must no longer generate the key pair, but receive it from the node. The block author thus remains the same from one restart to the next:

```rust
pub fn new(author: KeyPair, step_duration: Duration) -> Self {
    Self {
        author,
        step_duration,
    }
}
```

---

## Exercise

- Define the `Config` struct, which reads the `config.json` file, and implement the `key_pair` method;
- Make `DummyConsensus` receive the key pair as a parameter;
- Write a test that reads an identity generated by `create-config` and uses it to sign and verify a message.

---

## Open questions

The node is a program with its own identity, stored in the configuration. Still to be addressed:

- A genesis block identical on all nodes;
- Starting the node from its own configuration files.
