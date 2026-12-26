#!/usr/bin/env python3
"""Package a built binary (or the web dist directory) into a distributable archive.

  package.py desktop --target <triple> --binary <path> --label <label> --out <dir>
  package.py web --dist <dir> --label <label> --out <dir>

Writes <out>/gpui-cross-platform-<label>-<target|web>.(zip|tar.gz) and a .sha256 beside it.
Standard library only, so it runs unchanged on Windows, macOS and Linux runners.
"""
import argparse
import datetime
import hashlib
import os
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

NAME = "gpui-cross-platform"
APP_TITLE = "GPUI Cross Platform Demo"
BUNDLE_ID = "dev.gpui-cross-platform.demo"


def git(*args):
    try:
        return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout.strip()
    except Exception:
        return "unknown"


def version():
    for line in Path("Cargo.toml").read_text().splitlines():
        if line.startswith("version"):
            return line.split('"')[1]
    return "unknown"


def epoch():
    """Fixed timestamp for archive entries (reproducible); commit time unless overridden."""
    env = os.environ.get("SOURCE_DATE_EPOCH")
    if env:
        return int(env)
    ct = git("log", "-1", "--format=%ct")
    return int(ct) if ct.isdigit() else 0


def build_info(label, target):
    now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return (
        f"{APP_TITLE}\n"
        f"Version:    {version()}\n"
        f"Package:    {label}\n"
        f"Commit:     {git('rev-parse', 'HEAD')}\n"
        f"Target:     {target}\n"
        f"Packaged:   {now}\n"
    )


RUN_NOTES = {
    "windows": "Run gpui-cross-platform.exe. Windows may show a SmartScreen warning because the build is unsigned.\n",
    "macos": (
        f"Open '{APP_TITLE}.app'. The app is not signed or notarised, so Gatekeeper will block it at first.\n"
        f"Right-click the app and choose Open, or run: xattr -dr com.apple.quarantine '{APP_TITLE}.app'\n"
    ),
    "linux": (
        "Run ./gpui-cross-platform. Needs a Wayland or X11 session and a Vulkan driver.\n"
        "Runtime libraries (Debian/Ubuntu): libfontconfig1 libwayland-client0 libxkbcommon0 libxkbcommon-x11-0 libxcb1 libvulkan1\n"
    ),
    "web": "Serve this directory over HTTPS (or http://localhost) with any static web server. Open index.html through the server, not from disk.\n",
}


def os_of(target):
    if "windows" in target:
        return "windows"
    if "apple" in target:
        return "macos"
    return "linux"


def info_plist():
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>{APP_TITLE}</string>
<key>CFBundleDisplayName</key><string>{APP_TITLE}</string>
<key>CFBundleIdentifier</key><string>{BUNDLE_ID}</string>
<key>CFBundleExecutable</key><string>{NAME}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>{version()}</string>
<key>CFBundleShortVersionString</key><string>{version()}</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"""


def license_files():
    """Our licence plus the notices for the bundled font and the adapted text input."""
    third_party = (
        "Third-party notices\n===================\n\n"
        "IBM Plex Sans (bundled font) is licensed under the SIL Open Font License 1.1:\n\n"
        + Path("assets/fonts/IBM-Plex-OFL.txt").read_text()
        + "\n\nThe text input (src/text_input.rs) is adapted from the GPUI `input` example,\n"
        "Apache-2.0, https://github.com/zed-industries/gpui\n"
    )
    return [("LICENSE.txt", Path("LICENSE").read_bytes(), 0o644),
            ("THIRD_PARTY_NOTICES.txt", third_party.encode(), 0o644)]


def zip_add(z, arcname, data, mode, when):
    info = zipfile.ZipInfo(arcname, date_time=when)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = (0o100000 | mode) << 16
    z.writestr(info, data)


def tar_add(t, arcname, data, mode, when):
    import io
    info = tarfile.TarInfo(arcname)
    info.size = len(data)
    info.mode = mode
    info.mtime = when
    info.uname = info.gname = ""
    t.addfile(info, io.BytesIO(data))


def finish(path):
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    # newline="\n": on Windows the default would write CRLF and break `sha256sum -c`.
    with open(str(path) + ".sha256", "w", newline="\n") as f:
        f.write(f"{digest}  {path.name}\n")
    print(f"{path}  {path.stat().st_size} bytes  sha256 {digest}")


def package_desktop(a):
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    kind = os_of(a.target)
    base = f"{NAME}-{a.label}-{a.target}"
    binary = Path(a.binary).read_bytes()
    ts = epoch()
    when = tuple(datetime.datetime.fromtimestamp(max(ts, 315532800), datetime.timezone.utc).timetuple()[:6])
    files = [("BUILD_INFO.txt", build_info(a.label, a.target).encode(), 0o644),
             ("README.txt", RUN_NOTES[kind].encode(), 0o644)] + license_files()
    if kind == "macos":
        app = f"{APP_TITLE}.app"
        files += [(f"{app}/Contents/Info.plist", info_plist().encode(), 0o644),
                  (f"{app}/Contents/MacOS/{NAME}", binary, 0o755)]
    else:
        exe = NAME + (".exe" if kind == "windows" else "")
        files.append((exe, binary, 0o755))

    if kind == "linux":
        path = out / f"{base}.tar.gz"
        import gzip
        with open(path, "wb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=ts) as gz, \
                tarfile.open(fileobj=gz, mode="w") as t:
            for name, data, mode in files:
                tar_add(t, f"{base}/{name}", data, mode, ts)
    else:
        path = out / f"{base}.zip"
        with zipfile.ZipFile(path, "w") as z:
            for name, data, mode in files:
                zip_add(z, f"{base}/{name}", data, mode, when)
    finish(path)


def package_web(a):
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    dist = Path(a.dist)
    if not (dist / "index.html").exists():
        sys.exit(f"{dist}/index.html not found")
    base = f"{NAME}-{a.label}-web"
    ts = epoch()
    when = tuple(datetime.datetime.fromtimestamp(max(ts, 315532800), datetime.timezone.utc).timetuple()[:6])
    path = out / f"{base}.zip"
    with zipfile.ZipFile(path, "w") as z:
        for f in sorted(p for p in dist.rglob("*") if p.is_file()):
            zip_add(z, f"{base}/{f.relative_to(dist).as_posix()}", f.read_bytes(), 0o644, when)
        zip_add(z, f"{base}/BUILD_INFO.txt", build_info(a.label, "wasm32-unknown-unknown").encode(), 0o644, when)
        zip_add(z, f"{base}/README.txt", RUN_NOTES["web"].encode(), 0o644, when)
        for name, data, mode in license_files():
            zip_add(z, f"{base}/{name}", data, mode, when)
    finish(path)


def main():
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)
    d = sub.add_parser("desktop")
    d.add_argument("--target", required=True)
    d.add_argument("--binary", required=True)
    w = sub.add_parser("web")
    w.add_argument("--dist", required=True)
    for s in (d, w):
        s.add_argument("--label", required=True, help="e.g. nightly-20261223-abc1234 or v0.1.0")
        s.add_argument("--out", required=True)
    a = p.parse_args()
    (package_desktop if a.cmd == "desktop" else package_web)(a)


if __name__ == "__main__":
    main()
