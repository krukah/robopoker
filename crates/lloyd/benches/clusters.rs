use criterion::BatchSize;
use criterion::Criterion;
use deuce::*;
use lloyd::*;
use monge::*;
use pokerkit::Arbitrary;
use std::hint::black_box;
use std::time::Duration;

const K: usize = 32;
const N: usize = 1024;

fn main() {
    let turn = Observation::from(Street::Turn);
    let x = Histogram::from(Observation::from(Street::Turn));
    let y = Histogram::from(Observation::from(Street::Turn));
    let emd = EMD::random();
    let ref mut c = Criterion::default()
        .sample_size(10)
        .measurement_time(Duration::from_secs(1))
        .configure_from_args();
    c.bench_function("histogram of a turn observation", |b| b.iter(|| Histogram::from(black_box(turn))));
    c.bench_function("distance over equities", |b| b.iter(|| Equity::variation(&x, &y)));
    c.bench_function("distance over buckets, greedy", |b| b.iter(|| emd.heuristic().cost()));
    c.bench_function("distance over buckets, Sinkhorn", |b| b.iter(|| emd.sinkhorn().cost()));
    c.bench_function("8 k-means steps, Elkan bounds", |b| {
        let step = |mut layer: Layer<K, N, Bounds<K>>| layer.kmeans().with_bound(8).count();
        b.iter_batched(Layer::random, step, BatchSize::LargeInput);
    });
    c.bench_function("8 k-means steps, Hamerly bounds", |b| {
        let step = |mut layer: Layer<K, N, Hamerly<K>>| layer.kmeans().with_bound(8).count();
        b.iter_batched(Layer::random, step, BatchSize::LargeInput);
    });
    c.final_summary();
}
