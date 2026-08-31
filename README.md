# crcsum

A small Rust command line tool that computes CRC32 (IEEE) and Adler-32 checksums for files. It uses only the standard library and streams input in fixed-size chunks.

## Quick start

```sh
cargo run -- file.bin --algo crc32
```

Sample output for a file containing `123456789`:

```text
cbf43926  crc32  file.bin
```

The default algorithm is CRC32. To use Adler-32:

```sh
cargo run -- file.bin --algo adler32
```

```text
091e01de  adler32  file.bin
```

## How it works

The tool opens the file, reads it in 8 KiB chunks, and updates the selected checksum state as bytes arrive. It never reads the whole file into memory.

CRC32 uses the IEEE polynomial `0xEDB88320` with the usual initial and final XOR values. Adler-32 uses modulus `65521` and keeps the two running sums required by the format.

The checksum is printed as eight lowercase hexadecimal digits, followed by the algorithm name and the input path.

## Options

| Option | Meaning |
| --- | --- |
| `<file>` | Input file to read. Exactly one path is accepted. |
| `--algo crc32` | Compute CRC32. This is the default. |
| `--algo adler32` | Compute Adler-32. |
| `-h`, `--help` | Print usage and exit successfully. |

`--algo` also accepts `crc-32` and `adler-32` as aliases. Algorithm names are matched without regard to case.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Checksum printed, or help requested. |
| `1` | I/O error, unknown algorithm, missing file, or invalid arguments. |

Errors are written to stderr with an `error:` prefix.

## Project layout

- `src/main.rs` parses arguments and prints results.
- `src/crc.rs` contains the checksum implementations and streaming reader.
- `src/error.rs` defines the custom `CrcError` enum.
- `tests/integration.rs` checks known vectors and file handling.
- `Cargo.toml` keeps the dependency list empty.

## Development and tests

```sh
cargo test
cargo check --all-targets
```

The test suite covers the standard `123456789` vectors, empty input, file checksums, and unknown algorithm errors.

## Limitations

This is a checksum tool, not a cryptographic hash. CRC32 and Adler-32 can detect accidental changes but should not be used for authentication.

The output format is intentionally simple. The tool does not recurse into directories or read from stdin.

## License

MIT. See [LICENSE](LICENSE) for the full text.

Source: https://github.com/fhenj13/crcsum
