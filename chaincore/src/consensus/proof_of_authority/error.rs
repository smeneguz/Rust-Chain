use crate::consensus::consensus_algorithm::ConsensusAlgorithmError;

#[derive(Debug)]
pub enum ProofOfAuthorityError {
    MissingSigner,
}

impl ConsensusAlgorithmError for ProofOfAuthorityError {}
