use text_analyzer::analyze_text::analyze_text;
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use text_analyzer::get_contents_from_filepath;

fn no_punctuation_100mb(c: &mut Criterion) {
    let text = black_box(get_contents_from_filepath(String::from("resources/10MbTestFile.txt")));
    c.bench_function(
        "no punctuation 100Mb",
        |b| b.iter(|| analyze_text(&text, false))
    );
}

fn with_punctuation_100mb(c: &mut Criterion) {
    let text = black_box(get_contents_from_filepath(String::from("resources/10MbTestFile.txt")));
    c.bench_function(
        "with punctuation 100Mb",
        |b| b.iter(|| analyze_text(&text, true))
    );
}

criterion_group!(name = benches;
    config = Criterion::default();
    targets = no_punctuation_100mb, with_punctuation_100mb);
criterion_main!(benches);