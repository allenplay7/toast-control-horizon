"""Verify release shape and WASM SHA-512 without altering either."""
import hashlib
import sys
import tomllib
from pathlib import Path
from zipfile import ZipFile

package = Path(sys.argv[1])
with ZipFile(package) as archive:
    assert archive.testzip() is None, "Corrupt package"
    names = archive.namelist()
    assert len(set(names)) == len(names), "Duplicate archive path"
    manifest = tomllib.loads(archive.read("horizon-mod.toml").decode("utf-8"))
    assert manifest["id"] == "toastcontrol"
    assert manifest["version"] == "0.1.1"
    assert manifest["side"] == "client"
    assert manifest["api"] == "0.2"
    assert "native" not in manifest
    assert manifest["license"] == "MIT"
    assert archive.read("assets/toastcontrol/license.txt") == (
        Path(__file__).resolve().parents[1] / "LICENSE"
    ).read_bytes()
    wasm = archive.read("mod.wasm")
    assert wasm[:8] == b"\x00asm\x01\x00\x00\x00"
    assert hashlib.sha512(wasm).hexdigest() == manifest["wasm"]["sha512"]
    assert manifest["wasm"]["toolchain"].startswith("1.99.1 ")
print("Verified client WASM manifest, SHA-512, ZIP CRCs and MIT notice.")
