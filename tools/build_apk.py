#!/usr/bin/env python3
"""Builds the Android package without Gradle.

Needs Rust with the Android targets, a JDK, and the Android SDK with
platform 36, build-tools 36 and an NDK (found through ANDROID_HOME).

    python tools/build_apk.py                      debug key, arm64 + arm32 + x86_64
    python tools/build_apk.py --release            signed with ~/.android/vintik.properties
    python tools/build_apk.py --abi arm64-v8a      only one ABI, for quick tests
"""

import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ANDROID = ROOT / "android"
MIN_SDK, TARGET_SDK = 21, 36
ABIS = {
    "arm64-v8a": ("aarch64-linux-android", "aarch64-linux-android"),
    "armeabi-v7a": ("armv7-linux-androideabi", "armv7a-linux-androideabi"),
    "x86_64": ("x86_64-linux-android", "x86_64-linux-android"),
}
WINDOWS = os.name == "nt"
KEY = Path.home() / ".android/vintik.properties"


def run(*cmd, **kw):
    r = subprocess.run([str(c) for c in cmd], text=True, encoding="utf-8", errors="replace",
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if r.returncode:
        sys.exit(f"{Path(str(cmd[0])).name} failed:\n{r.stdout}")
    return r.stdout


def newest(folder):
    found = sorted(folder.glob("*"), key=lambda p: [int(x) for x in re.findall(r"\d+", p.name)])
    if not found:
        sys.exit(f"Nothing installed in {folder}")
    return found[-1]


def build_native(ndk, abis, lib_dir):
    host = next((ndk / "toolchains/llvm/prebuilt").iterdir()) / "bin"
    env = dict(os.environ)
    cmd = ["cargo", "build", "--release", "-p", "repair-android", "--message-format=json-render-diagnostics"]
    for abi in abis:
        target, clang = ABIS[abi]
        cmd += ["--target", target]
        key = "CARGO_TARGET_" + target.upper().replace("-", "_")
        env[key + "_LINKER"] = str(host / f"{clang}{MIN_SDK}-clang{'.cmd' if WINDOWS else ''}")
        # 16 KB pages are required by new devices.
        env[key + "_RUSTFLAGS"] = "-Clink-arg=-Wl,-z,max-page-size=16384 -Clink-arg=-Wl,--no-undefined"
    r = subprocess.run(cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    if r.returncode:
        sys.exit("cargo failed")
    libs = set(re.findall(r'"([^"]*librepair\.so)"', r.stdout))
    for abi in abis:
        src = next(p for p in libs if ABIS[abi][0] in p)
        dst = lib_dir / abi / "librepair.so"
        dst.parent.mkdir(parents=True)
        shutil.copy(src.replace("\\\\", "\\"), dst)


def build_java(sdk, tools, work, args, version, code):
    bat = ".bat" if WINDOWS else ""
    platform = sdk / f"platforms/android-{TARGET_SDK}/android.jar"
    res, manifest = work / "res", work / "AndroidManifest.xml"
    shutil.copytree(ANDROID / "res", res)
    text = (ANDROID / "AndroidManifest.xml").read_text("utf-8")
    if args.update_url:
        config = res / "values/config.xml"
        c = config.read_text("utf-8")
        other = args.update_url.rsplit("/", 1)[0] + "/update.json"
        c = re.sub(r'(name="update_url"[^>]*>)[^<]*', lambda m: m[1] + other, c)
        c = re.sub(r'(name="update_url_api"[^>]*>)[^<]*', lambda m: m[1] + args.update_url, c)
        c = c.replace('"insecure_updates">false', '"insecure_updates">true')
        config.write_text(c, "utf-8")
        text = text.replace("<application", '<application android:usesCleartextTraffic="true"')
    manifest.write_text(text, "utf-8")

    run(tools / "aapt2", "compile", "--dir", res, "-o", work / "res.zip")
    apk = work / "base.apk"
    # Recordings are played straight from the package, so they must not be packed.
    voices = ["-A", ANDROID / "assets", "-0", ".ogg"] if (ANDROID / "assets").exists() else []
    debug = [] if args.release else ["--debug-mode"]
    run(tools / "aapt2", "link", "-I", platform, "--manifest", manifest, "-o", apk, "--java", work / "gen",
        "--min-sdk-version", MIN_SDK, "--target-sdk-version", TARGET_SDK,
        "--version-name", version, "--version-code", code, "--auto-add-overlay", *debug, *voices, work / "res.zip")
    sources = [*(ANDROID / "java").rglob("*.java"), *(work / "gen").rglob("*.java")]
    run("javac", "-encoding", "UTF-8", "-source", "11", "-target", "11", "-Xlint:-options", "-nowarn",
        "-classpath", platform, "-d", work / "classes", *sources)
    run("jar", "cf", work / "classes.jar", "-C", work / "classes", ".")
    # d8 can remove unused code only together with rules; the app is small enough without.
    run(tools / f"d8{bat}", "--release", "--lib", platform, "--min-api", MIN_SDK, "--output", work, work / "classes.jar")
    return apk


def signing(args):
    if not args.release:
        store = Path.home() / ".android/debug.keystore"
        if not store.exists():
            store.parent.mkdir(exist_ok=True)
            run("keytool", "-genkeypair", "-keystore", store, "-storepass", "android", "-keypass", "android",
                "-alias", "androiddebugkey", "-dname", "CN=Android Debug,O=Android,C=US",
                "-keyalg", "RSA", "-validity", "10000")
        return store, "androiddebugkey", "android"
    if not KEY.exists():
        sys.exit(f"{KEY} is missing, see README")
    p = dict(l.strip().split("=", 1) for l in KEY.read_text("utf-8").splitlines() if "=" in l)
    return KEY.parent / p["storeFile"], p["keyAlias"], p["storePassword"]


def describe(apk, version):
    """Writes update.json, which has to be uploaded to the release together with the package."""
    config = (ANDROID / "res/values/config.xml").read_text("utf-8")
    page = re.search(r'name="update_url"[^>]*>([^<]*)/latest/download/', config)[1]
    data = apk.read_bytes()
    info = {"tag_name": f"v{version}", "assets": [{
        "name": apk.name, "size": len(data), "digest": "sha256:" + hashlib.sha256(data).hexdigest(),
        "browser_download_url": f"{page}/download/v{version}/{apk.name}",
    }]}
    apk.with_name("update.json").write_text(json.dumps(info, indent=2) + "\n", "utf-8")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--release", action="store_true")
    a.add_argument("--abi", action="append", choices=ABIS)
    a.add_argument("--version", help="override the version from Cargo.toml")
    a.add_argument("--update-url", help="other address for update checks, only for tests")
    a.add_argument("--out", type=Path)
    args = a.parse_args()
    if args.release and args.update_url:
        sys.exit("--update-url is not allowed in releases")

    version = args.version or re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text("utf-8"), re.M)[1]
    major, minor, patch = map(int, version.split("."))
    code = major * 10000 + minor * 100 + patch
    sdk = Path(os.environ.get("ANDROID_HOME") or sys.exit("ANDROID_HOME is not set"))
    tools = newest(sdk / "build-tools")
    ndk = newest(sdk / "ndk")
    abis = args.abi or list(ABIS)
    out = args.out or ROOT / "build" / f"Vintik-{version}{'' if args.release else '-debug'}.apk"
    out.parent.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="repair-") as tmp:
        work = Path(tmp)
        with concurrent.futures.ThreadPoolExecutor() as pool:
            java = pool.submit(build_java, sdk, tools, work, args, version, code)
            native = pool.submit(build_native, ndk, abis, work / "lib")
            apk = java.result()
            native.result()
        with zipfile.ZipFile(apk, "a", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            z.write(work / "classes.dex", "classes.dex")
            for abi in abis:
                # Stored, so that Android maps it directly from the package.
                z.write(work / "lib" / abi / "librepair.so", f"lib/{abi}/librepair.so", zipfile.ZIP_STORED)
        aligned = work / "aligned.apk"
        run(tools / "zipalign", "-P", "16", "4", apk, aligned)
        store, alias, password = signing(args)
        env = dict(os.environ, REPAIR_PASS=password)
        run(tools / f"apksigner{'.bat' if WINDOWS else ''}", "sign", "--ks", store, "--ks-key-alias", alias,
            "--ks-pass", "env:REPAIR_PASS", "--key-pass", "env:REPAIR_PASS", "--v4-signing-enabled", "false",
            "--out", aligned.with_name("signed.apk"), aligned, env=env)
        shutil.move(aligned.with_name("signed.apk"), out)
    if args.release:
        describe(out, version)
    print(f"{out}  {out.stat().st_size / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
