# key-lines

`key-lines` parses dianoia first-space stdout and refuses JSON. `world bandit` yields key `world` and value `bandit`.

`dianoia` docs say split on the first space only, and do not expect JSON. `dianoia-dataset` from `dianoia-host` writes JSONL. That JSONL is a different contract.

This is an independent crate. The library has no dependencies.

## Install

The library name is `key_lines`.

```rust
use key_lines::parse_line;

let line = parse_line("world bandit").unwrap();
assert_eq!(line.key, "world");
assert_eq!(line.value, "bandit");
assert!(parse_line("{\"world\":\"bandit\"}").is_err());
```

## Level 1 — first space only

The key is the text before the first space. The value is the remainder, including later spaces.

## Level 2 — `world bandit`

That line yields key `world` and value `bandit`.

## Level 3 — refuse JSON

A JSON object or array refuses. A JSON value after a key refuses.

## Level 4 — what a successful parse does not prove

A parsed key line does not prove that the mind improved. JSONL from `dianoia-dataset` is not this stdout.

## For agents

1. Split on the first space only.
2. Do not parse dianoia stdout as JSON.
3. On JSON, refuse the line.
4. Keep later spaces in the value.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
