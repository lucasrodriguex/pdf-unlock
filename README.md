# pdf-unlock

CLI to remove the password from a PDF. You must know the password: this tool does not crack passwords.

## Installation

Requires [uv](https://docs.astral.sh/uv/).

```sh
git clone git@github.com:lucasrodriguex/pdf-unlock.git
cd pdf-unlock
uv tool install --editable .
```

The `pdf-unlock` command becomes available globally (`~/.local/bin`).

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

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Wrong password or file not found |
| 2 | Output path is the same as the input |

## Development

```sh
uv sync --extra dev
uv run pytest
```
