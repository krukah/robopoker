# spar

Benchmark client for **Slumbot**, the research bot that has been the field's
reference opponent since 2016. Open access, no key, no quota.

The harness lives in [`bout`](../bout); this crate is the two-endpoint HTTP
surface, Slumbot's action-string grammar, and the chip-scale translation.

```bash
export DB_URL="postgresql://postgres:password@localhost:5432/robopoker"
cargo run --release --bin slumbot -- \
  --regime pluribus --version v1 \
  --variants blueprint*1,search*4 --hands 4096
```

Slumbot deals 200 BB off 50/100, which is `SLUMBOT_STACK = 400` in our chips. It
reports no AIVAT, so runs here are scored on raw chips only and need roughly
ten times the hands that a luck-adjusted score would to reach the same significance.
