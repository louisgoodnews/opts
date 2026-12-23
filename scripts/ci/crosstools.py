#!/usr/bin/env python3
"""Lets Cargo *check* the workspace for another operating system without that system's SDK.

`cargo check` and `cargo clippy` link nothing: they only need the build scripts of the dependencies
to succeed. Those call a C compiler, an archiver and pkg-config. This file stands in for the three:
it answers their questions and writes empty output files. All Rust code, with its `cfg(windows)`
and similar parts, is checked for real; **C code is not compiled and nothing can be run**.
"""
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
OS_TARGETS = {
    "linux": "x86_64-unknown-linux-gnu",
    "macos": "aarch64-apple-darwin",
    "windows": "x86_64-pc-windows-msvc",
}
_OUTPUT_FLAGS = ("-Fo", "/Fo", "-out:", "/out:", "-OUT:", "/OUT:", "-o")


def environment(target: str) -> dict[str, str]:
    """The variables that make build scripts for `target` use the stand-ins; the host's stay."""
    folder = ROOT / "target" / "ci-crosstools"
    folder.mkdir(parents=True, exist_ok=True)
    key, paths = target.replace("-", "_"), {}
    for tool in ("cc", "ar", "pkg-config"):
        if os.name == "nt":
            path = folder / f"{tool}.cmd"
            text = f'@"{sys.executable}" "{__file__}" {tool} %*\r\n'
        else:
            path = folder / tool
            text = f'#!/bin/sh\nexec "{sys.executable}" "{__file__}" {tool} "$@"\n'
        path.write_text(text, encoding="utf-8", newline="")
        path.chmod(0o755)
        paths[tool] = str(path)
    return {f"CC_{key}": paths["cc"], f"CXX_{key}": paths["cc"], f"AR_{key}": paths["ar"],
            f"RANLIB_{key}": paths["ar"], f"PKG_CONFIG_{key}": paths["pkg-config"],
            "PKG_CONFIG_ALLOW_CROSS": "1"}


def outputs(tool: str, args: list[str]) -> list[str]:
    """The files that the real tool would write."""
    if tool == "ar" and len(args) > 1 and args[0].lstrip("-")[:1] in ("c", "q", "r"):
        return [args[1]]
    found = []
    for index, arg in enumerate(args):
        flag = next((f for f in _OUTPUT_FLAGS if arg.startswith(f)), None)
        if flag and arg != flag:
            found.append(arg[len(flag):])
        elif flag and index + 1 < len(args):
            found.append(args[index + 1])
    return found


def main(argv: list[str]) -> int:
    tool, args = argv[0], argv[1:]
    if tool == "pkg-config":
        if "--version" in args or "--modversion" in args:
            print("1.0")
        return 0
    if "-E" in args:  # the `cc` crate asks which compiler this is
        print('#pragma message "clang"')
    for name in outputs(tool, args):
        Path(name).touch()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
