use criterion::Criterion;
use mccfr::*;
use roshambo::RpsEncoder;
use std::time::Duration;

type Rps = Tabular<RpsEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>;

fn main() {
    let ref mut c = Criterion::default()
        .sample_size(10)
        .measurement_time(Duration::from_secs(1))
        .configure_from_args();
    c.bench_function("16384 epochs", |b| b.iter(|| Rps::default().solve(1 << 14)));
    c.final_summary();
}
