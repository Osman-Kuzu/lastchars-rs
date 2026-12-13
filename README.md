# lastchars-rs
Print the last up-to-three Unicode characters of every line in one local UTF-8 text file.
## What it does
The program reads one local UTF-8 text file and prints the last up-to-three Unicode scalar values of each line, with a newline after every processed line. Blank lines stay blank, leading whitespace counts as characters, and a final line without a trailing newline is processed normally. An empty file produces no output. A wrong argument count exits 2 after printing usage to stderr; a missing, unreadable, or invalid UTF-8 file exits 1 after printing an error to stderr.
## Quick start
```
cargo run --quiet -- sample.txt
```
```
pha

eta
ere
```
The output keeps only each line's last three characters, including whitespace when it falls in that final three-character window. For example, `  ab` becomes ` ab` because the leading space counts. The program reads only the local file named on the command line.
## Tests
```
cargo test -j 1
```
Rust standard library only.
## Roadmap
Further work is tracked in [ROADMAP.md](ROADMAP.md), including optional streaming input for very large files.
