use std::sync::Once;

pub mod block;
pub mod blockchain;
pub mod consensus;
pub mod crypto;
pub mod errors;
pub mod mempool;
pub mod network;
pub mod transaction;

static INIT: Once = Once::new();

pub fn init_test_logger() {
    INIT.call_once(|| {
        env_logger::builder()
            .is_test(true)
            .filter_level(log::LevelFilter::Debug)
            .try_init()
            .ok();
    });
}
