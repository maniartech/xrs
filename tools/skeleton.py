#!/usr/bin/env python3
"""Writes xrs's stub modules: one Rust file per xlib Go file, with every
exported function's signature taken from uexl-rs's `xlib` crate and a body
that returns `not-implemented`.

Run once (step X0). The files it writes are then ported by hand, so running
it again would overwrite real code: it refuses if src/<pkg>/ already exists.

    python3 tools/skeleton.py ../uexl-rs ../x
"""
import os
import re
import sys

PKGS = ["calc", "datetime", "engineering", "finance", "information", "logical", "statistics", "text"]


def parse_bindings(path):
    """Yields (go_name, doc_lines, signature) from a generated xlib module."""
    lines = open(path).read().splitlines()
    i = 0
    while i < len(lines):
        if lines[i].startswith("/// Go `"):
            doc = []
            while lines[i].startswith("///"):
                doc.append(lines[i])
                i += 1
            assert lines[i].startswith("pub fn "), lines[i]
            sig = []
            while True:
                sig.append(lines[i])
                if lines[i].rstrip().endswith("{"):
                    break
                i += 1
            go_name = re.match(r"/// Go `([a-z]+\.\w+)`", doc[0]).group(1)
            yield go_name, doc, "\n".join(sig)
        i += 1


def go_files(xdir, pkg):
    """Maps each exported function of a Go package to its file stem."""
    out = {}
    d = os.path.join(xdir, pkg)
    for f in sorted(os.listdir(d)):
        if not f.endswith(".go") or f.endswith("_test.go"):
            continue
        for m in re.finditer(r"^func ([A-Z]\w*)\(", open(os.path.join(d, f)).read(), re.M):
            out[m.group(1)] = f[:-3]
    return out


def module_name(stem):
    return re.sub(r"[^a-z0-9_]", "_", stem.lower())


def main():
    uexl_rs, xdir = sys.argv[1], sys.argv[2]
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
    total = 0
    for pkg in PKGS:
        pdir = os.path.join(root, pkg)
        if os.path.exists(pdir):
            sys.exit(f"{pdir} exists; refusing to overwrite ported code")
        files = go_files(xdir, pkg)
        by_mod = {}
        for go_name, doc, sig in parse_bindings(os.path.join(uexl_rs, "xlib", "src", pkg + ".rs")):
            func = go_name.split(".", 1)[1]
            mod = module_name(files[func])
            if mod == pkg:
                # text/text.go: clippy's module_inception warns on text::text.
                mod += "_funcs"
            by_mod.setdefault(mod, []).append((go_name, doc, sig))
        os.makedirs(pdir)
        mods = sorted(by_mod)
        for mod in mods:
            items = by_mod[mod]
            body = "\n\n".join(
                "\n".join(doc) + "\n" + sig + f'\n    Err(Error::not_ported("{go_name}"))\n}}'
                for go_name, doc, sig in items
            )
            sigs = "\n".join(sig for _, _, sig in items)
            used = ["Error", "Result"] + [t for t in ("Complex", "Value") if re.search(rf"\b{t}\b", sigs)]
            go_file = files[items[0][0].split(".", 1)[1]] + ".go"
            text = (
                f"//! Go `{pkg}/{go_file}`.\n"
                "\n"
                "// Stub file: every function returns `not-implemented` until it is ported.\n"
                "// Remove this allow when the last stub here is gone.\n"
                "#![allow(unused_variables)]\n"
                "\n"
                f"use crate::{{{', '.join(sorted(used))}}};\n"
                "\n" + body + "\n"
            )
            open(os.path.join(pdir, mod + ".rs"), "w").write(text)
            total += len(items)
        n = sum(len(v) for v in by_mod.values())
        decls = "\n".join(f"mod {m};" for m in mods)
        uses = "\n".join(f"pub use {m}::*;" for m in mods)
        open(os.path.join(pdir, "mod.rs"), "w").write(
            f"//! Go package `github.com/maniartech/x/{pkg}` ({n} functions).\n\n{decls}\n\n{uses}\n"
        )
    print(f"wrote {total} stubs")


main()
