# key-lines guide

## dianoia stdout

Success is exit code 0. Stdout is zero or more lines. Each line is a key, one space, and a value. Split on the first space only.

```text
world bandit
seed 1
```

`world bandit` yields key `world` and value `bandit`.

## JSON is a different contract

Do not expect JSON from the `dianoia` binary. `dianoia-dataset` from `dianoia-host` writes JSONL. This crate refuses a line or block that starts with `{` or `[`.

## First space only

`identity-after abc def` yields key `identity-after` and value `abc def`. Later spaces stay in the value.

## Failure

Exit code 2 from dianoia is a process failure. This crate parses stdout lines. It does not run the binary and does not parse stderr.

## Empty lines

`parse_stdout` skips empty lines. A block with no remaining lines refuses.
