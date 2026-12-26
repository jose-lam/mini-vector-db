use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use mini_vector_db::distance::DistanceMetric;
use mini_vector_db::{FlatIndex, Pcg64, VectorIndex};

const SEED: u64 = 42;
const NUM_VECTORS: usize = 10_000;
const DIM: usize = 384;
const TOP_K: usize = 10;

fn bench_flat_search(c: &mut Criterion) {
    let mut rng = Pcg64::new(SEED);
    let query = rng.next_f32_vec(DIM);
    let mut flat_l2 = FlatIndex::new(DIM, DistanceMetric::L2);
    let mut flat_dot = FlatIndex::new(DIM, DistanceMetric::Dot);
    let mut flat_cosine = FlatIndex::new(DIM, DistanceMetric::Cosine);
    for _ in 0..NUM_VECTORS {
        let vec = rng.next_f32_vec(DIM);
        flat_l2.insert(&vec);
        flat_dot.insert(&vec);
        flat_cosine.insert(&vec);
    }

    let mut group = c.benchmark_group("flat_search_10k_384d");
    group.bench_function("l2", |b| {
        b.iter(|| black_box(flat_l2.search(black_box(&query), TOP_K)));
    });
    group.bench_function("dot", |b| {
        b.iter(|| black_box(flat_dot.search(black_box(&query), TOP_K)));
    });
    group.bench_function("cosine", |b| {
        b.iter(|| black_box(flat_cosine.search(black_box(&query), TOP_K)));
    });
    group.finish();
}
criterion_group!(benches, bench_flat_search);
criterion_main!(benches);
