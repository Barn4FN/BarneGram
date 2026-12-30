"""Build the independent BarneGram x64 client in a Visual Studio tools prompt."""

import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[1]
OUT = PROJECT / "out"
WAIT = PROJECT / ".agents/skills/process-inbox/scripts/workspace.py"


def run(*command, cwd=PROJECT, build=False):
    if build and WAIT.is_file():
        subprocess.run([sys.executable, WAIT, "build-wait"], cwd=PROJECT, check=True)
    subprocess.run(command, cwd=cwd, check=True)


def credentials(env):
    app_id = env.get("TDESKTOP_API_ID", "")
    app_hash = env.get("TDESKTOP_API_HASH", "")
    if (not re.fullmatch(r"[1-9][0-9]{0,9}", app_id)
            or int(app_id) > 2147483647
            or not re.fullmatch(r"[a-fA-F0-9]{32}", app_hash)):
        raise ValueError("Set TDESKTOP_API_ID and TDESKTOP_API_HASH for your Telegram application.")
    return [f"-DTDESKTOP_API_ID={app_id}", f"-DTDESKTOP_API_HASH={app_hash}"]


def build(args):
    run(sys.executable, HERE / "check_barnegram.py", "-v")
    if sys.platform != "win32" or os.getenv("Platform", "").lower() != "x64":
        raise ValueError("Run from an x64 Visual Studio Native Tools prompt on Windows.")
    if (HERE / "target").exists():
        raise ValueError("Use a public checkout without the private Telegram/build/target file.")
    api = (["-DTDESKTOP_API_TEST=ON"] if args.test_api else
           ["-DTDESKTOP_API_TEST=OFF", *credentials(os.environ)])
    compiler = shutil.which(args.iscc) if args.installer else None
    if args.installer and not compiler:
        raise ValueError("Install Inno Setup 6 and pass --iscc with the path to ISCC.exe.")
    if args.prepare:
        run("git", "submodule", "update", "--init", "--recursive")
        # The client links Breakpad without its separate ATL-based dump_syms tool.
        os.environ.setdefault("SKIP_DUMPSYMS", "1")
        run(sys.executable, HERE / "prepare/prepare.py", cwd=PROJECT.parent, build=True)
    if not (PROJECT / "cmake/run_cmake.py").is_file():
        raise ValueError("Missing submodules. Run with --prepare in a full Git checkout.")
    run(sys.executable, HERE.parent / "configure.py", "x64", *api,
        "-DDESKTOP_APP_ENABLE_LTO=OFF", cwd=HERE.parent, build=True)
    configs = ("Debug", "Release") if args.installer else ("Debug",)
    if args.release_only:
        configs = ("Release",)
    for config in configs:
        run("cmake", "--build", OUT, "--config", config, "--target", "Telegram", build=True)
        client = OUT / config / "BarneGram.exe"
        if not client.is_file():
            raise ValueError(f"Missing build output {client}")
        print(client)
    if args.installer:
        run("powershell.exe", "-NoProfile", "-File", HERE / "package_barnegram.ps1",
            "-ReleasePath", OUT / "Release", "-Iscc", compiler, build=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepare", action="store_true", help="initialize submodules and build dependencies")
    parser.add_argument("--installer", action="store_true", help="also build Release and package the x64 installer")
    parser.add_argument("--release-only", action="store_true", help="build the installer when Debug runs in a separate CI job")
    parser.add_argument("--test-api", action="store_true", help="use built-in test API settings for local testing only")
    parser.add_argument("--iscc", default="ISCC.exe", help="path to the Inno Setup compiler")
    args = parser.parse_args()
    if args.release_only and not args.installer:
        parser.error("--release-only requires --installer")
    try:
        build(args)
    except subprocess.CalledProcessError as error:
        # configure.py receives the app hash. Keep the command out of diagnostics.
        sys.exit(f"Build step failed with exit code {error.returncode}.")
    except (ValueError, OSError) as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main()
