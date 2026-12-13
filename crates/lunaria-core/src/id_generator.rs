use idgen_rs::{FastIdGenerator, IGOptions};
use std::sync::LazyLock;

static GENERATOR: LazyLock<FastIdGenerator> = LazyLock::new(|| {
    let options = IGOptions::builder(1)
        .worker_id_bit_length(10)
        .seq_bit_length(12)
        .build();

    FastIdGenerator::new(&options)
});

pub(crate) fn next_id() -> anyhow::Result<i64> {
    Ok(i64::try_from(GENERATOR.next_id())?)
}
