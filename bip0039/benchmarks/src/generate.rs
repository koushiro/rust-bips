use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

const WORDS: [usize; 4] = [12, 15, 18, 24];

fn bench_generate(c: &mut Criterion) {
    for words in WORDS {
        let mut group = c.benchmark_group("generate");

        group.bench_function(format!("tiny-bip39 ({} words)", words), |b| {
            use tiny_bip39::{Language, Mnemonic, MnemonicType};

            let mnemonic_type = match words {
                12 => MnemonicType::Words12,
                15 => MnemonicType::Words15,
                18 => MnemonicType::Words18,
                24 => MnemonicType::Words24,
                _ => unreachable!("unsupported word count"),
            };

            b.iter(|| {
                let mnemonic = black_box(Mnemonic::new(mnemonic_type, Language::English));
                let _phrase = mnemonic.phrase();
            });
        });

        group.bench_function(format!("bip39 ({} words)", words), |b| {
            use bip39::{Mnemonic, WordCount};

            let count = match words {
                12 => WordCount::Words12,
                15 => WordCount::Words15,
                18 => WordCount::Words18,
                24 => WordCount::Words24,
                _ => unreachable!("unsupported word count"),
            };

            b.iter(|| {
                let _phrase = black_box({
                    let mnemonic = Mnemonic::generate(count).unwrap();
                    mnemonic.to_string()
                });
            });
        });

        group.bench_function(format!("coins-bip39 ({} words)", words), |b| {
            use coins_bip39::{English, Mnemonic, WordCount};

            let count = match words {
                12 => WordCount::Twelve,
                15 => WordCount::Fifteen,
                18 => WordCount::Eighteen,
                24 => WordCount::TwentyFour,
                _ => unreachable!("unsupported word count"),
            };

            b.iter(|| {
                let _phrase = black_box({
                    let mut rng = rand::rng();
                    let mnemonic = <Mnemonic<English>>::random(count, &mut rng);
                    mnemonic.to_phrase()
                });
            });
        });

        group.bench_function(format!("bip0039 ({} words)", words), |b| {
            use bip0039::{Mnemonic, WordCount};

            let count = match words {
                12 => WordCount::Words12,
                15 => WordCount::Words15,
                18 => WordCount::Words18,
                24 => WordCount::Words24,
                _ => unreachable!("unsupported word count"),
            };

            b.iter(|| {
                let mnemonic = black_box(<Mnemonic>::generate(count));
                let _phrase = mnemonic.phrase();
            });
        });

        group.finish();
    }
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(50);
    targets = bench_generate,
);
criterion_main!(benches);
