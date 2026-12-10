# Benchmarks

- Hardware: Apple M1 Pro
- Toolchain: rustc 1.100.0 (0ef1bc386 2026-11-09)

## generate

```bash
cargo bench --bench generate -- --quiet
# Or just bench generate
```

```text
generate/tiny-bip39 (12 words)
                        time:   [496.75 ns 519.56 ns 549.68 ns]
generate/bip39 (12 words)
                        time:   [1.6053 µs 1.6530 µs 1.7141 µs]
generate/coins-bip39 (12 words)
                        time:   [748.16 µs 755.40 µs 763.85 µs]
generate/bip0039 (12 words)
                        time:   [241.49 ns 244.08 ns 247.02 ns]

generate/tiny-bip39 (15 words)
                        time:   [551.30 ns 575.25 ns 606.39 ns]
generate/bip39 (15 words)
                        time:   [1.6966 µs 1.8566 µs 2.0561 µs]
generate/coins-bip39 (15 words)
                        time:   [959.14 µs 1.0350 ms 1.1686 ms]
generate/bip0039 (15 words)
                        time:   [284.05 ns 309.14 ns 344.80 ns]

generate/tiny-bip39 (18 words)
                        time:   [626.03 ns 697.38 ns 814.74 ns]
generate/bip39 (18 words)
                        time:   [1.6663 µs 1.6951 µs 1.7254 µs]
generate/coins-bip39 (18 words)
                        time:   [1.3015 ms 1.4206 ms 1.5286 ms]
generate/bip0039 (18 words)
                        time:   [404.56 ns 415.19 ns 428.43 ns]

generate/tiny-bip39 (24 words)
                        time:   [693.80 ns 706.61 ns 726.47 ns]
generate/bip39 (24 words)
                        time:   [1.7651 µs 1.7902 µs 1.8179 µs]
generate/coins-bip39 (24 words)
                        time:   [1.4957 ms 1.5341 ms 1.5961 ms]
generate/bip0039 (24 words)
                        time:   [390.72 ns 396.21 ns 403.13 ns]
```

## from_entropy

```bash
cargo bench --bench from_entropy -- --quiet
# Or just bench from_entropy
```

```text
from_entropy/tiny-bip39 (12 words)
                        time:   [462.41 ns 464.70 ns 467.36 ns]
from_entropy/bip39 (12 words)
                        time:   [587.88 ns 602.64 ns 619.71 ns]
from_entropy/coins-bip39 (12 words)
                        time:   [730.72 µs 735.21 µs 739.77 µs]
from_entropy/bip0039 (12 words)
                        time:   [235.51 ns 242.53 ns 255.31 ns]

from_entropy/tiny-bip39 (15 words)
                        time:   [525.84 ns 528.76 ns 532.34 ns]
from_entropy/bip39 (15 words)
                        time:   [636.14 ns 650.60 ns 675.12 ns]
from_entropy/coins-bip39 (15 words)
                        time:   [944.85 µs 973.57 µs 1.0099 ms]
from_entropy/bip0039 (15 words)
                        time:   [277.24 ns 278.36 ns 279.68 ns]

from_entropy/tiny-bip39 (18 words)
                        time:   [587.65 ns 605.76 ns 626.57 ns]
from_entropy/bip39 (18 words)
                        time:   [683.95 ns 705.84 ns 735.94 ns]
from_entropy/coins-bip39 (18 words)
                        time:   [1.0866 ms 1.0933 ms 1.1038 ms]
from_entropy/bip0039 (18 words)
                        time:   [321.31 ns 332.25 ns 348.03 ns]

from_entropy/tiny-bip39 (24 words)
                        time:   [667.01 ns 676.12 ns 688.96 ns]
from_entropy/bip39 (24 words)
                        time:   [839.18 ns 883.12 ns 933.17 ns]
from_entropy/coins-bip39 (24 words)
                        time:   [1.4744 ms 1.4923 ms 1.5142 ms]
from_entropy/bip0039 (24 words)
                        time:   [409.33 ns 418.93 ns 431.26 ns]
```

## from_phrase

```bash
cargo bench --bench from_phrase -- --quiet
# Or just bench from_phrase
```

```text
from_phrase/tiny-bip39 (12 words)
                        time:   [1.4646 µs 1.4697 µs 1.4749 µs]
from_phrase/bip39 (12 words)
                        time:   [2.1661 µs 2.3536 µs 2.6145 µs]
from_phrase/coins-bip39 (12 words)
                        time:   [1.7137 ms 1.7235 ms 1.7346 ms]
from_phrase/bip0039 (12 words)
                        time:   [681.67 ns 693.94 ns 714.40 ns]

from_phrase/tiny-bip39 (15 words)
                        time:   [1.7423 µs 1.7524 µs 1.7647 µs]
from_phrase/bip39 (15 words)
                        time:   [2.4737 µs 2.4986 µs 2.5420 µs]
from_phrase/coins-bip39 (15 words)
                        time:   [2.1525 ms 2.2491 ms 2.4155 ms]
from_phrase/bip0039 (15 words)
                        time:   [832.78 ns 839.03 ns 846.05 ns]

from_phrase/tiny-bip39 (18 words)
                        time:   [1.9837 µs 2.0021 µs 2.0231 µs]
from_phrase/bip39 (18 words)
                        time:   [2.9241 µs 2.9378 µs 2.9569 µs]
from_phrase/coins-bip39 (18 words)
                        time:   [2.5597 ms 2.5948 ms 2.6561 ms]
from_phrase/bip0039 (18 words)
                        time:   [967.25 ns 979.03 ns 1.0003 µs]

from_phrase/tiny-bip39 (24 words)
                        time:   [2.5384 µs 2.5557 µs 2.5806 µs]
from_phrase/bip39 (24 words)
                        time:   [4.1653 µs 4.4313 µs 4.7809 µs]
from_phrase/coins-bip39 (24 words)
                        time:   [3.5940 ms 3.6496 ms 3.7186 ms]
from_phrase/bip0039 (24 words)
                        time:   [1.2845 µs 1.2979 µs 1.3116 µs]

from_normalized_phrase/bip39 (12 words)
                        time:   [2.0548 µs 2.1262 µs 2.2304 µs]
from_normalized_phrase/bip0039 (12 words)
                        time:   [670.43 ns 677.69 ns 686.12 ns]

from_normalized_phrase/bip39 (15 words)
                        time:   [2.5510 µs 2.6167 µs 2.7134 µs]
from_normalized_phrase/bip0039 (15 words)
                        time:   [836.91 ns 887.48 ns 963.99 ns]

from_normalized_phrase/bip39 (18 words)
                        time:   [2.8382 µs 2.9544 µs 3.1624 µs]
from_normalized_phrase/bip0039 (18 words)
                        time:   [1.0783 µs 1.1215 µs 1.1764 µs]

from_normalized_phrase/bip39 (24 words)
                        time:   [3.8495 µs 3.9114 µs 3.9765 µs]
from_normalized_phrase/bip0039 (24 words)
                        time:   [1.3083 µs 1.4598 µs 1.6484 µs]
```

## to_seed

```bash
cargo bench --bench to_seed -- --quiet
# Or just bench to_seed
```

```text
to_seed/tiny-bip39 (12 words)
                        time:   [1.0017 ms 1.0246 ms 1.0632 ms]
to_seed/bip39 (12 words)
                        time:   [1.1122 ms 1.1328 ms 1.1619 ms]
to_seed/coins-bip39 (12 words)
                        time:   [1.2175 ms 1.2405 ms 1.2660 ms]
to_seed/bip0039 (12 words)
                        time:   [475.56 µs 524.08 µs 604.91 µs]

to_seed/tiny-bip39 (15 words)
                        time:   [1.0048 ms 1.0138 ms 1.0243 ms]
to_seed/bip39 (15 words)
                        time:   [1.1673 ms 1.1859 ms 1.2117 ms]
to_seed/coins-bip39 (15 words)
                        time:   [1.4457 ms 1.5015 ms 1.5743 ms]
to_seed/bip0039 (15 words)
                        time:   [474.54 µs 478.01 µs 481.82 µs]

to_seed/tiny-bip39 (18 words)
                        time:   [1.0103 ms 1.0218 ms 1.0364 ms]
to_seed/bip39 (18 words)
                        time:   [1.1128 ms 1.1267 ms 1.1420 ms]
to_seed/coins-bip39 (18 words)
                        time:   [1.5447 ms 1.5727 ms 1.6104 ms]
to_seed/bip0039 (18 words)
                        time:   [482.12 µs 492.97 µs 505.39 µs]

to_seed/tiny-bip39 (24 words)
                        time:   [1.0012 ms 1.0206 ms 1.0507 ms]
to_seed/bip39 (24 words)
                        time:   [1.1166 ms 1.1257 ms 1.1373 ms]
to_seed/coins-bip39 (24 words)
                        time:   [1.9279 ms 1.9703 ms 2.0496 ms]
to_seed/bip0039 (24 words)
                        time:   [483.49 µs 490.38 µs 499.69 µs]
```
