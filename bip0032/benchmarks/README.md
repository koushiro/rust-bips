# Benchmarks

- Hardware: Apple M1 Pro
- Toolchain: rustc 1.99.1 (58cf8f9c3 2026-10-13)

## Master key generation

```bash
cargo bench --bench keygen -- --quiet
# Or just bench keygen
```

```text
keygen/bitcoin (secp256k1)
                        time:   [1.0936 µs 1.1494 µs 1.2206 µs]
keygen/coins-bip32 (k256::ecdsa)
                        time:   [21.978 µs 22.261 µs 22.685 µs]
keygen/bip32 (k256)     time:   [439.92 ns 443.27 ns 448.42 ns]
keygen/bip32 (k256::ecdsa)
                        time:   [21.914 µs 22.199 µs 22.664 µs]
keygen/bip0032 (k256)   time:   [487.21 ns 493.14 ns 501.32 ns]
keygen/bip0032 (secp256k1)
                        time:   [478.26 ns 485.99 ns 496.15 ns]
```

## Derivation

```bash
cargo bench --bench derive -- --quiet
# Or just bench derive
```

```text
derive/bitcoin (secp256k1)
                        time:   [141.82 µs 144.47 µs 147.62 µs]
derive/coins-bip32 (k256::ecdsa)
                        time:   [114.23 µs 116.89 µs 120.48 µs]
derive/bip32 (k256)     time:   [174.95 µs 179.27 µs 187.20 µs]
derive/bip32 (k256::ecdsa)
                        time:   [112.05 µs 112.81 µs 113.79 µs]
derive/bip0032 (k256)   time:   [67.443 µs 68.120 µs 68.962 µs]
derive/bip0032 (secp256k1)
                        time:   [111.13 µs 112.13 µs 113.49 µs]
```

## Serialization

### xprv decode

```bash
cargo bench --bench xprv_decode -- --quiet
# Or just bench xprv_decode
```

```text
xprv_decode/bitcoin (secp256k1)
                        time:   [9.9148 µs 9.9730 µs 10.041 µs]
xprv_decode/coins-bip32 (k256::ecdsa)
                        time:   [26.566 µs 26.926 µs 27.361 µs]
xprv_decode/bip32 (k256)
                        time:   [5.4723 µs 5.4875 µs 5.5059 µs]
xprv_decode/bip32 (k256::ecdsa)
                        time:   [26.704 µs 26.800 µs 26.905 µs]
xprv_decode/bip0032 (k256)
                        time:   [5.4970 µs 5.5307 µs 5.5800 µs]
xprv_decode/bip0032 (secp256k1)
                        time:   [5.5932 µs 5.8313 µs 6.2373 µs]
```

### xprv encode

```bash
cargo bench --bench xprv_encode -- --quiet
# Or just bench xprv_encode
```

```text
xprv_encode/bitcoin (secp256k1)
                        time:   [9.4838 µs 9.6023 µs 9.7743 µs]
xprv_encode/coins-bip32 (k256::ecdsa)
                        time:   [8.6298 µs 8.6612 µs 8.6960 µs]
xprv_encode/bip32 (k256)
                        time:   [9.1372 µs 9.1920 µs 9.2670 µs]
xprv_encode/bip32 (k256::ecdsa)
                        time:   [9.1728 µs 9.2284 µs 9.2922 µs]
xprv_encode/bip0032 (k256)
                        time:   [9.1265 µs 9.2565 µs 9.4601 µs]
xprv_encode/bip0032 (secp256k1)
                        time:   [9.1011 µs 9.1372 µs 9.1790 µs]
```

### xpub decode

```bash
cargo bench --bench xpub_decode -- --quiet
# Or just bench xpub_decode
```

```text
xpub_decode/bitcoin (secp256k1)
                        time:   [13.777 µs 13.927 µs 14.129 µs]
xpub_decode/coins-bip32 (k256::ecdsa)
                        time:   [10.066 µs 10.307 µs 10.681 µs]
xpub_decode/bip32 (k256)
                        time:   [10.483 µs 10.560 µs 10.650 µs]
xpub_decode/bip32 (k256::ecdsa)
                        time:   [10.501 µs 10.614 µs 10.770 µs]
xpub_decode/bip0032 (k256)
                        time:   [10.470 µs 10.557 µs 10.692 µs]
xpub_decode/bip0032 (secp256k1)
                        time:   [9.2781 µs 9.3197 µs 9.3632 µs]
```

### xpub encode

```bash
cargo bench --bench xpub_encode -- --quiet
# Or just bench xpub_encode
```

```text
xpub_encode/bitcoin (secp256k1)
                        time:   [9.7982 µs 10.230 µs 10.932 µs]
xpub_encode/coins-bip32 (k256::ecdsa)
                        time:   [8.7006 µs 8.7331 µs 8.7743 µs]
xpub_encode/bip32 (k256)
                        time:   [9.0249 µs 9.0519 µs 9.0861 µs]
xpub_encode/bip32 (k256::ecdsa)
                        time:   [9.0894 µs 9.1189 µs 9.1487 µs]
xpub_encode/bip0032 (k256)
                        time:   [9.7583 µs 10.722 µs 12.235 µs]
xpub_encode/bip0032 (secp256k1)
                        time:   [9.1195 µs 9.1651 µs 9.2288 µs]
```
