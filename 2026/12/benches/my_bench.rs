use std::hint::black_box;

use aoc_2025_xx::{file_parser::FileParser, solve_pt1};
use criterion::{Criterion, criterion_group, criterion_main};

fn bench_pt1(c: &mut Criterion) {
    let my_file = FileParser::new("data/input.txt");
    let my_data = my_file.get_str();
    c.bench_function("Part 1", move |b| b.iter(|| solve_pt1(black_box(my_data))));
}

criterion_group! {
name = benches;
config= Criterion::default();
targets= bench_pt1
}
criterion_main!(benches);
