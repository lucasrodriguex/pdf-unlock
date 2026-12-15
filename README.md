# pdf-unlock

CLI to remove the password from a PDF. You must know the password: this tool does not crack passwords.

## Installation

Requires [Rust](https://rustup.rs/) (cargo).

```sh
git clone git@github.com:lucasrodriguex/pdf-unlock.git
cd pdf-unlock
cargo install --path .
```

The `pdf-unlock` command becomes available globally (`~/.cargo/bin`).

## Usage

```sh
pdf-unlock file.pdf                  # prompts for the password (hidden input)
pdf-unlock file.pdf -p mypassword    # password on the command line
PDF_PASSWORD=mypassword pdf-unlock file.pdf
pdf-unlock file.pdf -o out.pdf       # set the output file
```

- Without `-o`, the output is `<name>_unlocked.pdf`. The original file is not modified.
- Password lookup order: `-p`, the `PDF_PASSWORD` environment variable, then a prompt.
- Avoid `-p` on shared machines: the password is visible in the process list and shell history. Prefer the prompt or `PDF_PASSWORD`.
- Existing output files are not overwritten unless you pass `-f`/`--force`. Output is created with owner-only permissions (0600).
- For PDFs that open normally but block printing or copying (permissions password), press Enter at the prompt to use an empty password.

Supported encryption: RC4 (40 and 128 bit) and AES (128 and 256 bit).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Wrong password or file not found |
| 2 | Output path is the same as the input |

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
