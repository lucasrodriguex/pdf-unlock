"""CLI to remove the password from an encrypted PDF (you must know the password)."""
import argparse
import getpass
import os
import sys
from pathlib import Path
from typing import List, Optional

from pypdf import PdfReader, PdfWriter


class UnlockError(Exception):
    pass


def default_output_path(source: Path) -> Path:
    return source.with_name(f"{source.stem}_unlocked{source.suffix}")


def unlock_pdf(source: Path, output: Path, password: str) -> None:
    if not source.is_file():
        raise UnlockError(f"input file not found: {source!s} (expected an existing .pdf)")
    reader = PdfReader(str(source))
    if reader.is_encrypted and reader.decrypt(password) == 0:
        raise UnlockError(f"wrong password for {source!s}")
    writer = PdfWriter(clone_from=reader)
    with output.open("wb") as handle:
        writer.write(handle)


def resolve_password(cli_value: Optional[str]) -> str:
    if cli_value is not None:
        return cli_value
    env_value = os.environ.get("PDF_PASSWORD")
    if env_value is not None:
        return env_value
    return getpass.getpass("PDF password: ")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="pdf-unlock", description=__doc__)
    parser.add_argument("input", type=Path, help="encrypted PDF")
    parser.add_argument("-o", "--output", type=Path, help="output path (default: <name>_unlocked.pdf)")
    parser.add_argument("-p", "--password", help="password (else $PDF_PASSWORD, else prompt)")
    return parser


def main(argv: Optional[List[str]] = None) -> int:
    args = build_parser().parse_args(argv)
    output = args.output or default_output_path(args.input)
    if output.resolve() == args.input.resolve():
        print(f"error: output must differ from input: {output!s}", file=sys.stderr)
        return 2
    try:
        unlock_pdf(args.input, output, resolve_password(args.password))
    except UnlockError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(f"saved: {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
