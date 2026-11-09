use std::{fs, io::Write, path::Path};

use chaincore::crypto::{
    backends::ActiveCryptoBackend,
    crypto_backend::{CryptoBackend, CryptoKey},
    KeyPair,
};
use clap::Parser;
use log::debug;
use serde_json::{json, Value};

#[derive(Parser, Debug)]
#[command()]
pub struct Args {
    /// The output directory of the node's configuration files
    #[arg()]
    pub directory: String,
}

#[derive(Clone)]
enum TemplateType {
    Config,
    Genesis,
}

impl TemplateType {
    pub fn path(&self) -> String {
        String::from(
            Path::new("templates")
                .join(self.filename())
                .to_str()
                .unwrap(),
        )
    }

    pub fn fallback(&self) -> String {
        match self {
            TemplateType::Config => include_str!("../../defaults/config.json").to_string(),
            TemplateType::Genesis => include_str!("../../defaults/genesis.json").to_string(),
        }
    }

    fn filename(&self) -> &'static str {
        match self {
            TemplateType::Config => "config.json",
            TemplateType::Genesis => "genesis.json",
        }
    }

    fn load(&self) -> String {
        fs::read_to_string(self.path()).unwrap_or_else(|_| self.fallback())
    }

    fn render(&self, key_pair: &KeyPair) -> String {
        match self {
            TemplateType::Config => with_identity(&self.load(), key_pair),
            TemplateType::Genesis => with_genesis_identity(&self.load(), key_pair),
        }
    }

    pub fn save(&self, path: &Path, key_pair: &KeyPair) {
        let content = self.render(key_pair);
        let path = path.join(self.filename());

        write_file(&path, &content);
    }
}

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

pub fn with_genesis_identity(template: &str, key_pair: &KeyPair) -> String {
    let mut genesis: Value = serde_json::from_str(template).expect("Invalid genesis template");

    genesis["genesis_identity"] = identity_json(&ActiveCryptoBackend::generate_keypair());
    genesis["coinbase"][0]["address"] = json!(hex::encode(key_pair.public_key.to_bytes()));

    serde_json::to_string_pretty(&genesis).expect("Unable to serialize the genesis file")
}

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

    println!("Configuration created at {}", output_path.to_str().unwrap());
}

#[cfg(test)]
mod tests;
