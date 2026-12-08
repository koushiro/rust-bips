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
                        time:   [478.87 ns 485.05 ns 493.40 ns]
generate/bip39 (12 words)
                        time:   [1.5336 µs 1.5416 µs 1.5496 µs]
generate/coins-bip39 (12 words)
                        time:   [709.99 µs 716.77 µs 726.47 µs]
generate/bip0039 (12 words)
                        time:   [231.88 ns 233.11 ns 234.56 ns]

generate/tiny-bip39 (15 words)
                        time:   [542.59 ns 545.62 ns 548.75 ns]
generate/bip39 (15 words)
                        time:   [1.5928 µs 1.6111 µs 1.6343 µs]
generate/coins-bip39 (15 words)
                        time:   [883.34 µs 889.07 µs 896.03 µs]
generate/bip0039 (15 words)
                        time:   [271.07 ns 272.26 ns 273.50 ns]

generate/tiny-bip39 (18 words)
                        time:   [592.14 ns 596.71 ns 601.65 ns]
generate/bip39 (18 words)
                        time:   [1.6299 µs 1.6422 µs 1.6567 µs]
generate/coins-bip39 (18 words)
                        time:   [1.0732 ms 1.0870 ms 1.1025 ms]
generate/bip0039 (18 words)
                        time:   [309.72 ns 311.79 ns 313.79 ns]

generate/tiny-bip39 (24 words)
                        time:   [696.90 ns 703.18 ns 712.20 ns]
generate/bip39 (24 words)
                        time:   [1.7833 µs 1.8032 µs 1.8320 µs]
generate/coins-bip39 (24 words)
                        time:   [1.4142 ms 1.4247 ms 1.4357 ms]
generate/bip0039 (24 words)
                        time:   [385.27 ns 386.90 ns 388.91 ns]
```

## from_entropy

```bash
cargo bench --bench from_entropy -- --quiet
# Or just bench from_entropy
```

```text
from_entropy/tiny-bip39 (12 words)
                        time:   [466.55 ns 471.16 ns 476.18 ns]
from_entropy/bip39 (12 words)
                        time:   [582.82 ns 586.57 ns 591.45 ns]
from_entropy/coins-bip39 (12 words)
                        time:   [736.08 µs 740.83 µs 747.08 µs]
from_entropy/bip0039 (12 words)
                        time:   [258.96 ns 274.54 ns 296.23 ns]

from_entropy/tiny-bip39 (15 words)
                        time:   [584.76 ns 623.94 ns 676.86 ns]
from_entropy/bip39 (15 words)
                        time:   [654.44 ns 664.13 ns 675.34 ns]
from_entropy/coins-bip39 (15 words)
                        time:   [983.11 µs 1.0618 ms 1.2062 ms]
from_entropy/bip0039 (15 words)
                        time:   [289.33 ns 297.78 ns 306.89 ns]

from_entropy/tiny-bip39 (18 words)
                        time:   [645.00 ns 692.32 ns 755.14 ns]
from_entropy/bip39 (18 words)
                        time:   [719.50 ns 756.34 ns 807.25 ns]
from_entropy/coins-bip39 (18 words)
                        time:   [1.1602 ms 1.2449 ms 1.3731 ms]
from_entropy/bip0039 (18 words)
                        time:   [327.98 ns 338.24 ns 352.18 ns]

from_entropy/tiny-bip39 (24 words)
                        time:   [675.27 ns 704.47 ns 756.82 ns]
from_entropy/bip39 (24 words)
                        time:   [887.88 ns 972.75 ns 1.1039 µs]
from_entropy/coins-bip39 (24 words)
                        time:   [1.4977 ms 1.5149 ms 1.5338 ms]
from_entropy/bip0039 (24 words)
                        time:   [388.25 ns 390.85 ns 394.17 ns]
```

## from_phrase

```bash
cargo bench --bench from_phrase -- --quiet
# Or just bench from_phrase
```

```text
from_phrase/tiny-bip39 (12 words)
                        time:   [1.4901 µs 1.5129 µs 1.5410 µs]
from_phrase/bip39 (12 words)
                        time:   [2.0261 µs 2.0388 µs 2.0548 µs]
from_phrase/coins-bip39 (12 words)
                        time:   [1.7131 ms 1.7228 ms 1.7328 ms]
from_phrase/bip0039 (12 words)
                        time:   [697.26 ns 704.14 ns 711.45 ns]

from_phrase/tiny-bip39 (15 words)
                        time:   [1.7334 µs 1.7486 µs 1.7676 µs]
from_phrase/bip39 (15 words)
                        time:   [2.4895 µs 2.5126 µs 2.5406 µs]
from_phrase/coins-bip39 (15 words)
                        time:   [2.1390 ms 2.1501 ms 2.1628 ms]
from_phrase/bip0039 (15 words)
                        time:   [839.98 ns 859.71 ns 887.08 ns]

from_phrase/tiny-bip39 (18 words)
                        time:   [1.9716 µs 1.9854 µs 2.0028 µs]
from_phrase/bip39 (18 words)
                        time:   [2.9218 µs 2.9787 µs 3.0766 µs]
from_phrase/coins-bip39 (18 words)
                        time:   [2.5881 ms 2.6082 ms 2.6287 ms]
from_phrase/bip0039 (18 words)
                        time:   [976.61 ns 985.20 ns 996.06 ns]

from_phrase/tiny-bip39 (24 words)
                        time:   [2.5382 µs 2.5627 µs 2.5973 µs]
from_phrase/bip39 (24 words)
                        time:   [3.8177 µs 3.8461 µs 3.8817 µs]
from_phrase/coins-bip39 (24 words)
                        time:   [3.4306 ms 3.4579 ms 3.4932 ms]
from_phrase/bip0039 (24 words)
                        time:   [1.2337 µs 1.2456 µs 1.2606 µs]

from_normalized_phrase/bip39 (12 words)
                        time:   [1.9520 µs 1.9644 µs 1.9797 µs]
from_normalized_phrase/bip0039 (12 words)
                        time:   [666.72 ns 673.14 ns 680.67 ns]

from_normalized_phrase/bip39 (15 words)
                        time:   [2.3712 µs 2.3886 µs 2.4073 µs]
from_normalized_phrase/bip0039 (15 words)
                        time:   [805.09 ns 812.90 ns 825.01 ns]

from_normalized_phrase/bip39 (18 words)
                        time:   [2.8050 µs 2.8305 µs 2.8576 µs]
from_normalized_phrase/bip0039 (18 words)
                        time:   [945.01 ns 1.0057 µs 1.1344 µs]

from_normalized_phrase/bip39 (24 words)
                        time:   [3.8214 µs 4.0310 µs 4.3882 µs]
from_normalized_phrase/bip0039 (24 words)
                        time:   [1.2486 µs 1.2702 µs 1.2988 µs]
```

## to_seed

```bash
cargo bench --bench to_seed -- --quiet
# Or just bench to_seed
```

```text
to_seed/tiny-bip39 (12 words)
                        time:   [986.94 µs 993.61 µs 1.0011 ms]
to_seed/bip39 (12 words)
                        time:   [1.0951 ms 1.1002 ms 1.1063 ms]
to_seed/coins-bip39 (12 words)
                        time:   [1.1780 ms 1.1964 ms 1.2205 ms]
to_seed/bip0039 (12 words)
                        time:   [466.65 µs 473.52 µs 483.06 µs]

to_seed/tiny-bip39 (15 words)
                        time:   [987.12 µs 994.85 µs 1.0040 ms]
to_seed/bip39 (15 words)
                        time:   [1.1004 ms 1.1089 ms 1.1210 ms]
to_seed/coins-bip39 (15 words)
                        time:   [1.3557 ms 1.3752 ms 1.4073 ms]
to_seed/bip0039 (15 words)
                        time:   [469.99 µs 477.09 µs 486.37 µs]

to_seed/tiny-bip39 (18 words)
                        time:   [984.81 µs 999.02 µs 1.0221 ms]
to_seed/bip39 (18 words)
                        time:   [1.0989 ms 1.1046 ms 1.1116 ms]
to_seed/coins-bip39 (18 words)
                        time:   [1.5242 ms 1.5342 ms 1.5467 ms]
to_seed/bip0039 (18 words)
                        time:   [466.64 µs 476.00 µs 488.14 µs]

to_seed/tiny-bip39 (24 words)
                        time:   [993.80 µs 1.0056 ms 1.0229 ms]
to_seed/bip39 (24 words)
                        time:   [1.1150 ms 1.1270 ms 1.1435 ms]
to_seed/coins-bip39 (24 words)
                        time:   [1.8740 ms 1.8818 ms 1.8906 ms]
to_seed/bip0039 (24 words)
                        time:   [464.25 µs 471.45 µs 481.02 µs]
```
