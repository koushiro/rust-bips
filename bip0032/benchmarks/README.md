# Benchmarks

- Hardware: Apple M1 Pro
- Toolchain: rustc 1.100.0 (0ef1bc386 2026-11-09)

## Master key generation

```bash
cargo bench --bench keygen -- --quiet
# Or just bench keygen
```

```text
keygen/bitcoin (secp256k1)
                        time:   [1.0563 µs 1.0600 µs 1.0646 µs]
keygen/coins-bip32 (k256::ecdsa)
                        time:   [21.713 µs 21.776 µs 21.847 µs]
keygen/bip32 (k256)     time:   [439.47 ns 441.10 ns 442.91 ns]
keygen/bip32 (k256::ecdsa)
                        time:   [22.323 µs 22.502 µs 22.717 µs]
keygen/bip0032 (k256)   time:   [474.28 ns 476.04 ns 477.99 ns]
keygen/bip0032 (secp256k1)
                        time:   [463.42 ns 466.47 ns 470.44 ns]
```

## Derivation

```bash
cargo bench --bench derive -- --quiet
# Or just bench derive
```

```text
derive/bitcoin (secp256k1)
                        time:   [137.55 µs 137.94 µs 138.37 µs]
derive/coins-bip32 (k256::ecdsa)
                        time:   [110.84 µs 111.12 µs 111.44 µs]
derive/bip32 (k256)     time:   [174.60 µs 175.70 µs 176.88 µs]
derive/bip32 (k256::ecdsa)
                        time:   [110.01 µs 110.39 µs 110.78 µs]
derive/bip0032 (k256)   time:   [66.432 µs 66.672 µs 66.940 µs]
derive/bip0032 (secp256k1)
                        time:   [109.64 µs 109.94 µs 110.29 µs]
```

## Serialization

### xprv decode

```bash
cargo bench --bench xprv_decode -- --quiet
# Or just bench xprv_decode
```

```text
xprv_decode/bitcoin (secp256k1)
                        time:   [9.7649 µs 9.8148 µs 9.8718 µs]
xprv_decode/coins-bip32 (k256::ecdsa)
                        time:   [26.723 µs 28.075 µs 29.849 µs]
xprv_decode/bip32 (k256)
                        time:   [5.4913 µs 5.5695 µs 5.6672 µs]
xprv_decode/bip32 (k256::ecdsa)
                        time:   [26.865 µs 26.963 µs 27.065 µs]
xprv_decode/bip0032 (k256)
                        time:   [5.4891 µs 5.5812 µs 5.7322 µs]
xprv_decode/bip0032 (secp256k1)
                        time:   [5.4810 µs 5.5129 µs 5.5480 µs]
```

### xprv encode

```bash
cargo bench --bench xprv_encode -- --quiet
# Or just bench xprv_encode
```

```text
xprv_encode/bitcoin (secp256k1)
                        time:   [9.5165 µs 9.6177 µs 9.7362 µs]
xprv_encode/coins-bip32 (k256::ecdsa)
                        time:   [8.7292 µs 8.7972 µs 8.8728 µs]
xprv_encode/bip32 (k256)
                        time:   [9.4906 µs 9.5719 µs 9.6701 µs]
xprv_encode/bip32 (k256::ecdsa)
                        time:   [9.4560 µs 9.5333 µs 9.6387 µs]
xprv_encode/bip0032 (k256)
                        time:   [9.3441 µs 9.3766 µs 9.4135 µs]
xprv_encode/bip0032 (secp256k1)
                        time:   [9.6032 µs 9.9787 µs 10.424 µs]
```

### xpub decode

```bash
cargo bench --bench xpub_decode -- --quiet
# Or just bench xpub_decode
```

```text
xpub_decode/bitcoin (secp256k1)
                        time:   [14.005 µs 14.681 µs 16.042 µs]
xpub_decode/coins-bip32 (k256::ecdsa)
                        time:   [10.091 µs 10.142 µs 10.198 µs]
xpub_decode/bip32 (k256)
                        time:   [10.624 µs 10.743 µs 10.935 µs]
xpub_decode/bip32 (k256::ecdsa)
                        time:   [10.747 µs 10.824 µs 10.915 µs]
xpub_decode/bip0032 (k256)
                        time:   [10.758 µs 11.133 µs 11.625 µs]
xpub_decode/bip0032 (secp256k1)
                        time:   [9.3966 µs 9.8637 µs 10.653 µs]
```

### xpub encode

```bash
cargo bench --bench xpub_encode -- --quiet
# Or just bench xpub_encode
```

```text
xpub_encode/bitcoin (secp256k1)
                        time:   [9.4169 µs 9.5955 µs 9.8675 µs]
xpub_encode/coins-bip32 (k256::ecdsa)
                        time:   [8.6504 µs 8.6845 µs 8.7241 µs]
xpub_encode/bip32 (k256)
                        time:   [9.1380 µs 9.1832 µs 9.2342 µs]
xpub_encode/bip32 (k256::ecdsa)
                        time:   [9.1299 µs 9.2361 µs 9.3956 µs]
xpub_encode/bip0032 (k256)
                        time:   [9.1339 µs 9.2158 µs 9.3195 µs]
xpub_encode/bip0032 (secp256k1)
                        time:   [9.2264 µs 9.3606 µs 9.5293 µs]
```
