use criterion::Criterion;
use deuce::*;
use std::hint::black_box;
use std::time::Duration;

fn main() {
    let hand = Hand::from(Observation::from(Street::Rive));
    let turn = Observation::from(Street::Turn);
    let river = Observation::from(Street::Rive);
    let ref mut c = Criterion::default()
        .sample_size(10)
        .measurement_time(Duration::from_secs(1))
        .configure_from_args();
    c.bench_function("rank a 7-card hand", |b| b.iter(|| Strength::from(Evaluator::from(black_box(hand)))));
    c.bench_function("river equity", |b| b.iter(|| black_box(river).equity()));
    c.bench_function("draw a river observation", |b| b.iter(|| Observation::from(Street::Rive)));
    c.bench_function("canonicalize a turn observation", |b| b.iter(|| Isomorphism::from(black_box(turn))));
    c.bench_function("list the flop observations", |b| b.iter(|| ObservationIterator::from(Street::Flop).count()));
    c.bench_function("list the flop isomorphisms", |b| b.iter(|| IsomorphismIterator::from(Street::Flop).count()));
    c.final_summary();
}
