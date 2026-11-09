use std::sync::Once;

pub mod crypto;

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
