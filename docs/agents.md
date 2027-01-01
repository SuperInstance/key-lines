# key-lines agent contract

## Call

- `parse_line(line) -> Result<KeyLine, ParseError>`
- `parse_stdout(text) -> Result<Vec<KeyLine>, ParseError>`

## Success

`Ok(KeyLine)` means the line split on the first space. `world bandit` yields key `world` and value `bandit`.

`parse_stdout` returns one `KeyLine` per non-empty line.

## Failure

| Error | Meaning |
|---|---|
| `ParseError::Empty` | the line or block was empty |
| `ParseError::MissingSpace` | the line had no first space |
| `ParseError::Json` | the text was JSON |
| `ParseError::EmptyKey` | the key was empty |

On any error, emit no key line.

## Invariants

- Split on the first space only.
- Later spaces stay in the value.
- JSON refuses.
- This crate does not run `dianoia`.
- This crate does not parse JSONL.

## Out of scope

Running the `dianoia` binary, parsing stderr, JSONL datasets, mind files, and training.

## Does not prove

A parsed `world bandit` line does not prove that the demo improved.

A successful parse does not prove that stdout came from `dianoia`.

Refusing JSON does not prove that `dianoia-dataset` JSONL is invalid.

A key line does not prove chess skill.
