use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use crate::block::Block;

pub struct BlockStore {
    path: PathBuf,
    file: File,
}

fn open_for_append(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .create(true)
        .append(true)
        .open(path)
}

fn to_line(block: &Block) -> io::Result<String> {
    let mut line = serde_json::to_string(block)?;
    line.push('\n');

    Ok(line)
}

impl BlockStore {
    pub fn open(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
            file: open_for_append(path)?,
        })
    }

    pub fn append(&mut self, block: &Block) -> io::Result<()> {
        self.file.write_all(to_line(block)?.as_bytes())?;
        self.file.sync_data()
    }

    pub fn rewrite(&mut self, blocks: &[Block]) -> io::Result<()> {
        let temporary = self.path.with_extension("tmp");
        let mut file = File::create(&temporary)?;

        for block in blocks {
            file.write_all(to_line(block)?.as_bytes())?;
        }

        file.sync_data()?;
        fs::rename(&temporary, &self.path)?;

        self.file = open_for_append(&self.path)?;

        Ok(())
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
