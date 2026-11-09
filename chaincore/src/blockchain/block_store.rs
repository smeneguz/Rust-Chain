use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

use crate::block::Block;

pub struct BlockStore {
    file: File,
}

impl BlockStore {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .create(true)
            .append(true)
            .open(path)?;

        Ok(Self { file })
    }

    pub fn append(&mut self, block: &Block) -> io::Result<()> {
        let mut line = serde_json::to_string(block)?;
        line.push('\n');

        self.file.write_all(line.as_bytes())?;
        self.file.sync_data()
    }

    pub fn read_blocks(&mut self) -> io::Result<Vec<Block>> {
        let mut content = String::new();

        self.file.seek(SeekFrom::Start(0))?;
        self.file.read_to_string(&mut content)?;

        let complete = content.rfind('\n').map_or(0, |position| position + 1);

        if complete < content.len() {
            self.file.set_len(complete as u64)?;
        }

        let mut blocks = Vec::new();

        for line in content[..complete].lines() {
            blocks.push(serde_json::from_str(line)?);
        }

        Ok(blocks)
    }
}

#[cfg(test)]
mod tests;
