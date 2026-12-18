# HashViz

HashViz is a small Rust command-line program that turns a string into a repeatable, grid-based ASCII visualization. Give it the same string and options and it will produce the same pattern each time.

```sh
cargo run -- "hello, world"
```

The program prints a bordered grid containing characters from the input and empty cells. The exact pattern depends on the input.

## Why

Hashes are usually shown as numbers or hexadecimal text. HashViz offers a more visual way to distinguish input strings: it uses a string as a deterministic seed, then scatters characters over a two-dimensional grid with clustered areas of higher density. This makes it useful for quick visual comparisons, terminal output, and experimenting with seed-based patterns.

HashViz is a visualization, not a cryptographic hash utility. It does not print or verify a cryptographic digest.

## How it works

- The input string is hashed with XXH64 and used to seed an internal pseudorandom number generator.
- The seed controls the grid's density clusters, occupied cells, and character choices.
- By default, the input's characters are used as the glyph pool. More frequent characters are more likely to appear.
- `--str=...` supplies a different glyph pool and frequency distribution while keeping the positional pattern seeded by the input string.
- Spaces in the glyph pool are ignored; unoccupied cells are printed as spaces.
- The default grid is 40 columns by 16 rows.

The output is deterministic for a given seed string, glyph string, and grid size. Different inputs can still produce similar looking patterns; the visualization is not a unique identifier.

## Requirements

- Rust and Cargo (the 2024 edition toolchain)

## Build and run

Clone or download the project, then run it from the project directory:

```sh
cargo run -- "your input string"
```

To build an executable first:

```sh
cargo build --release
./target/release/HashViz "your input string"
```

On systems where executable names are case-normalized or awkward to type, Cargo can run the package directly:

```sh
cargo run --release -- "your input string"
```

## Usage

```text
HashViz [OPTIONS] <seed string>

Options:
  --dimx=N, -x=N   Set the grid width (default: 40)
  --dimy=N, -y=N   Set the grid height (default: 16)
  --str=TEXT       Use TEXT as the glyph pool instead of the seed string
  -d, --debug      Print parsed options before the grid
  -h, --help       Help option (currently prints no usage text)
```

With Cargo, put `--` before the program's arguments so Cargo passes them to HashViz. The seed is a positional string. Quote it if it contains spaces or shell-special characters.

## Examples

Render the same seed at the default size:

```sh
cargo run -- "open sesame"
```

Choose a wider grid:

```sh
cargo run -- "open sesame" --dimx=64 --dimy=20
```

The short dimension options work too:

```sh
cargo run -- "open sesame" -x=64 -y=20
```

Use a custom glyph pool. Repeated characters affect their relative frequency:

```sh
cargo run -- "open sesame" --str="0123456789abcdef"
cargo run -- "open sesame" --str="***+++..."
```

Show the parsed settings before the visualization:

```sh
cargo run -- "open sesame" --dimx=50 --dimy=18 --str="abc123" --debug
```

Save the output to a text file:

```sh
cargo run -- "open sesame" --dimx=50 --dimy=18 > pattern.txt
```

## Project layout

- `src/main.rs` parses the options and generates the grid.
- `src/helper.rs` contains the command-line argument handling.
- `src/random.rs` implements the seeded pseudorandom generator.
- `Cargo.toml` defines the Rust package and its XXH64 dependency.

## License

HashViz is distributed under the GNU General Public License version 3. See [LICENSE](LICENSE).
