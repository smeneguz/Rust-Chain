use crate::block::Block;

#[derive(Debug)]
pub enum BlockValidationError<'a> {
    InvalidBlock(&'a Block),
    InvalidBlockIndex(u32),
}
