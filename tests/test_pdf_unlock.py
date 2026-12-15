from pathlib import Path

import pytest
from pypdf import PdfReader, PdfWriter

from pdf_unlock import UnlockError, default_output_path, main, unlock_pdf


def make_encrypted_pdf(path: Path, password: str) -> None:
    writer = PdfWriter()
    writer.add_blank_page(width=100, height=100)
    writer.encrypt(password)
    with path.open("wb") as handle:
        writer.write(handle)


def test_default_output_path() -> None:
    assert default_output_path(Path("/a/b.pdf")) == Path("/a/b_unlocked.pdf")


def test_unlock_removes_encryption(tmp_path: Path) -> None:
    src, out = tmp_path / "s.pdf", tmp_path / "o.pdf"
    make_encrypted_pdf(src, "secret")
    unlock_pdf(src, out, "secret")
    assert not PdfReader(str(out)).is_encrypted


def test_wrong_password(tmp_path: Path) -> None:
    src = tmp_path / "s.pdf"
    make_encrypted_pdf(src, "secret")
    with pytest.raises(UnlockError, match="wrong password"):
        unlock_pdf(src, tmp_path / "o.pdf", "nope")


def test_main_exit_codes(tmp_path: Path) -> None:
    src = tmp_path / "s.pdf"
    make_encrypted_pdf(src, "secret")
    assert main([str(src), "-p", "secret"]) == 0
    assert (tmp_path / "s_unlocked.pdf").exists()
    assert main([str(src), "-p", "bad", "-o", str(tmp_path / "x.pdf")]) == 1
    assert main([str(src), "-p", "secret", "-o", str(src)]) == 2


def test_refuses_to_overwrite_existing_output(tmp_path: Path) -> None:
    src, out = tmp_path / "s.pdf", tmp_path / "o.pdf"
    make_encrypted_pdf(src, "secret")
    out.write_text("keep me")
    assert main([str(src), "-p", "secret", "-o", str(out)]) == 1
    assert out.read_text() == "keep me"
    assert main([str(src), "-p", "secret", "-o", str(out), "--force"]) == 0


def test_output_is_owner_only(tmp_path: Path) -> None:
    src, out = tmp_path / "s.pdf", tmp_path / "o.pdf"
    make_encrypted_pdf(src, "secret")
    unlock_pdf(src, out, "secret")
    assert out.stat().st_mode & 0o077 == 0


def test_corrupt_pdf_gives_clean_error(tmp_path: Path) -> None:
    bad = tmp_path / "bad.pdf"
    bad.write_bytes(b"not a pdf")
    with pytest.raises(UnlockError, match="cannot process"):
        unlock_pdf(bad, tmp_path / "o.pdf", "")
