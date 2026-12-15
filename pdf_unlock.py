"""CLI to remove the password from an encrypted PDF (you must know the password)."""
import argparse
import getpass
import os
import sys
from pathlib import Path
from typing import List, Optional

from pypdf import PdfReader, PdfWriter
from pypdf.errors import PyPdfError


class UnlockError(Exception):
    pass


def default_output_path(source: Path) -> Path:
    return source.with_name(f"{source.stem}_unlocked{source.suffix}")


def unlock_pdf(source: Path, output: Path, password: str) -> None:
    if not source.is_file():
        raise UnlockError(f"input file not found: {source!s} (expected an existing .pdf)")
    try:
        reader = PdfReader(str(source))
        if reader.is_encrypted and reader.decrypt(password) == 0:
            raise UnlockError(f"wrong password for {source!s}")
        writer = PdfWriter(clone_from=reader)
        write_private(writer, output)
    except (PyPdfError, OSError, ValueError) as error:
        raise UnlockError(f"cannot process {source!s}: {error}") from error


def write_private(writer: PdfWriter, output: Path) -> None:
    """Write with owner-only permissions; refuse to follow an existing file."""
    descriptor = os.open(output, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    try:
        with os.fdopen(descriptor, "wb") as handle:
            writer.write(handle)
    except BaseException:
        output.unlink(missing_ok=True)
        raise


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
    parser.add_argument(
        "-p", "--password",
        help="password (else $PDF_PASSWORD, else prompt). Visible in the process list and shell history; prefer the prompt",
    )
    parser.add_argument("-f", "--force", action="store_true", help="overwrite the output file if it exists")
    return parser


def main(argv: Optional[List[str]] = None) -> int:
    args = build_parser().parse_args(argv)
    output = args.output or default_output_path(args.input)
    if output.resolve() == args.input.resolve():
        print(f"error: output must differ from input: {output!s}", file=sys.stderr)
        return 2
    if args.force:
        output.unlink(missing_ok=True)
    try:
        unlock_pdf(args.input, output, resolve_password(args.password))
    except UnlockError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(f"saved: {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
