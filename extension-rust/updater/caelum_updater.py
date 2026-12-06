#!/usr/bin/env python3
"""Cross-platform Native Messaging Host for Caelum Prompt Studio auto-updates."""

import json
import os
import shutil
import struct
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

ALLOWED_HOSTS = {
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "github-releases.githubusercontent.com",
    "codeload.github.com",
}
MAX_ZIP_BYTES = 100 * 1024 * 1024  # 100 MB

if os.name == "nt":
    import msvcrt

    msvcrt.setmode(sys.stdin.fileno(), os.O_BINARY)
    msvcrt.setmode(sys.stdout.fileno(), os.O_BINARY)


def read_message():
    raw_len = sys.stdin.buffer.read(4)
    if not raw_len or len(raw_len) < 4:
        return None
    msg_len = struct.unpack("<I", raw_len)[0]
    if msg_len == 0 or msg_len > 1024 * 1024:
        return None
    payload = sys.stdin.buffer.read(msg_len)
    if len(payload) < msg_len:
        return None
    return json.loads(payload.decode("utf-8"))


def send_message(obj):
    encoded = json.dumps(obj).encode("utf-8")
    sys.stdout.buffer.write(struct.pack("<I", len(encoded)))
    sys.stdout.buffer.write(encoded)
    sys.stdout.buffer.flush()


def validate_url(url: str) -> str:
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme != "https":
        raise ValueError("Only HTTPS download URLs are allowed")
    host = (parsed.hostname or "").lower()
    if host not in ALLOWED_HOSTS:
        raise ValueError(f"Untrusted download host: {host}")
    return url


def safe_extract_zip(zip_path: Path, target_dir: Path) -> None:
    target_resolved = target_dir.resolve()
    with zipfile.ZipFile(zip_path, "r") as zf:
        for info in zf.infolist():
            if (info.external_attr >> 16) & 0o170000 == 0o120000:
                raise ValueError(f"Symlink entry blocked: {info.filename}")
            member_path = (target_resolved / info.filename).resolve()
            if member_path != target_resolved and target_resolved not in member_path.parents:
                raise ValueError(f"Unsafe zip entry path: {info.filename}")
            if info.is_dir():
                member_path.mkdir(parents=True, exist_ok=True)
            else:
                member_path.parent.mkdir(parents=True, exist_ok=True)
                with zf.open(info, "r") as src, open(member_path, "wb") as dst:
                    shutil.copyfileobj(src, dst)


def find_manifest_root(extract_dir: Path) -> Path:
    direct = extract_dir / "manifest.json"
    if direct.is_file():
        return extract_dir
    for candidate in extract_dir.rglob("manifest.json"):
        if candidate.is_file():
            return candidate.parent
    raise ValueError("Release archive does not contain manifest.json")


def detect_target_dir(script_dir: Path) -> Path:
    parent = script_dir.parent
    dist_dir = parent / "dist"
    if dist_dir.is_dir():
        return dist_dir
    if (parent / "manifest.json").is_file():
        return parent
    return dist_dir


def copy_tree_overwrite(src_dir: Path, dst_dir: Path) -> None:
    dst_dir.mkdir(parents=True, exist_ok=True)
    for item in src_dir.iterdir():
        if item.name == "updater":
            continue
        target = dst_dir / item.name
        if item.is_dir():
            if target.exists() and target.is_file():
                target.unlink()
            copy_tree_overwrite(item, target)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(item, target)


def download_file(download_url: str, zip_path: Path) -> None:
    req = urllib.request.Request(
        download_url,
        headers={"User-Agent": "Caelum-Updater/1.0"},
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            total = 0
            with open(zip_path, "wb") as out:
                while True:
                    chunk = resp.read(65536)
                    if not chunk:
                        break
                    total += len(chunk)
                    if total > MAX_ZIP_BYTES:
                        raise ValueError("Release archive exceeds 100 MB limit")
                    out.write(chunk)
        return
    except urllib.error.URLError as exc:
        reason = str(getattr(exc, "reason", exc))
        if "CERTIFICATE_VERIFY_FAILED" not in reason or os.name == "nt":
            raise

    import subprocess

    curl_bin = shutil.which("curl")
    if not curl_bin:
        raise RuntimeError("SSL certificate verify failed and curl fallback is unavailable")
    subprocess.run(
        [curl_bin, "-fsSL", "--max-time", "60", "-o", str(zip_path), download_url],
        check=True,
    )
    if zip_path.stat().st_size > MAX_ZIP_BYTES:
        raise ValueError("Release archive exceeds 100 MB limit")


def apply_update(download_url: str) -> None:
    validate_url(download_url)

    script_dir = Path(__file__).resolve().parent
    target_dir = detect_target_dir(script_dir)
    backup_dir = script_dir.parent / f".{target_dir.name}.backup"

    with tempfile.TemporaryDirectory(prefix="caelum_upd_") as tmp:
        tmp_path = Path(tmp)
        zip_path = tmp_path / "release.zip"
        extract_dir = tmp_path / "extracted"
        extract_dir.mkdir(parents=True, exist_ok=True)

        download_file(download_url, zip_path)

        if not zipfile.is_zipfile(zip_path):
            raise ValueError("Downloaded file is not a valid zip archive")

        safe_extract_zip(zip_path, extract_dir)
        new_dist_src = find_manifest_root(extract_dir)

        staged_dir = tmp_path / "staged_dist"
        shutil.copytree(new_dist_src, staged_dir)

        if backup_dir.exists():
            shutil.rmtree(backup_dir, ignore_errors=True)

        if target_dir.exists():
            copy_tree_overwrite(target_dir, backup_dir)
        try:
            copy_tree_overwrite(staged_dir, target_dir)
            if backup_dir.exists():
                shutil.rmtree(backup_dir, ignore_errors=True)
        except Exception:
            if backup_dir.exists():
                copy_tree_overwrite(backup_dir, target_dir)
            raise


def main():
    try:
        msg = read_message()
        if not msg:
            send_message({"ok": False, "error": "Empty native message"})
            return
        action = msg.get("action")
        if action == "ping":
            send_message({"ok": True, "version": "1.0.0"})
            return
        if action != "update":
            send_message({"ok": False, "error": "Unsupported action"})
            return
        url = msg.get("download_url", "")
        if not url:
            send_message({"ok": False, "error": "Missing download_url"})
            return
        apply_update(url)
        send_message({"ok": True})
    except Exception as exc:
        send_message({"ok": False, "error": str(exc)})


if __name__ == "__main__":
    main()
