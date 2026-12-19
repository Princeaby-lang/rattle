# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Buzztail, which makes build files for packages of crates that bring none.

A package is a folder with a `buzztail.json` and its crates' sources, and nothing in it runs when Bazel reads it. Each of
its crates becomes a `rattle_library` as in this module, so it is proved like one. See rfcs/0000-packages.md.
"""

_MANIFEST = "buzztail.json"
_FOLDERS = ["lemmas", "proofs", "specs", "src"]
_SOURCES = (".antt", ".rs", ".rt")
_BUILD_FILES = ["BUILD", "BUILD.bazel", "MODULE.bazel", "REPO.bazel", "WORKSPACE", "WORKSPACE.bazel"]

# Starlark has no `while`, so a walk through a crate's folders needs a limit.
_MOST_FOLDERS = 10000

# The largest number that a setting takes. Bazel's own limit is at 32 bits.
_MOST = 1 << 20

_LETTERS = "abcdefghijklmnopqrstuvwxyz"
_DIGITS = "0123456789"

# What a crate may set, with the type of each. `rattle_library` describes them.
_SETTINGS = {
    "axioms": "list",
    "const_eval": "bool",
    "deps": "list",
    "large": "bool",
    "proof_megabytes": "int",
    "sliced": "bool",
    "test_deps": "list",
    "threads": "int",
    "unproved": "list",
    "unproved_tests": "list",
}

# The RFC has these, and no code reads them yet. So a manifest can't have them, rather than have them ignored.
_LATER = ["requires", "sha256", "url"]

_BUILD = """load("{rules}", "rattle_library")

rattle_library(
{attributes}
)
"""

def _check_keys(what, value, required, optional = []):
    if type(value) != "dict":
        fail("%s has to be an object, not %s" % (what, value))
    for key in value:
        if key in _LATER:
            fail("%s has `%s`, which Buzztail does not support yet" % (what, key))
        if key not in required and key not in optional:
            fail("%s has an unknown key `%s`" % (what, key))
    for key in required:
        if key not in value:
            fail("%s needs `%s`" % (what, key))

def _check_version(what, version):
    parts = version.split(".") if type(version) == "string" else []
    if len(parts) != 3 or [it for it in parts if not it.isdigit() or it != str(int(it))]:
        fail("%s needs a version of three numbers, like \"0.1.0\", not %s" % (what, version))

def _consists_of(text, characters):
    return not [it for it in text.elems() if it not in characters]

def _library(ctx):
    """The names of our own library's crates."""
    folder = ctx.path(Label("//library/std:BUILD.bazel")).dirname.dirname
    return [it.basename for it in folder.readdir() if it.get_child("BUILD.bazel").exists]

def _read(ctx, file):
    manifest = json.decode(ctx.read(file), default = None)
    if manifest == None:
        fail("%s is not valid JSON" % file)
    return manifest

def _child(folder, name):
    """What `folder` has under this name. It can't be a link, which could lead out of the package."""
    child = folder.get_child(name)
    if not child.exists:
        fail("%s is missing, or is a symbolic link to nothing" % child)
    if str(child.realpath) != str(folder.realpath.get_child(name)):
        fail("%s is a symbolic link, which a package can't have" % child)
    return child

def _crate_folder(what, package, path):
    parts = path.split("/") if type(path) == "string" else [""]
    if parts == ["."]:
        return package
    if [it for it in parts if it in ["", ".", ".."]]:
        fail("%s needs a `path` in its package, like \"http\" or \".\", not \"%s\"" % (what, path))
    folder = package
    for part in parts:
        folder = _child(folder, part)
    if not folder.is_dir:
        fail("%s has the `path` \"%s\", which is no folder" % (what, path))
    return folder

def _sources(crate):
    """The crate's source files, by their paths from its folder."""
    found = {}

    # `readdir` has Bazel watch what is in the folder, so that a new one of these is seen, and `exists` would not.
    folders = [(it.basename, _child(crate, it.basename)) for it in crate.readdir() if it.basename in _FOLDERS]
    for _ in range(_MOST_FOLDERS):
        if not folders:
            return found
        path, folder = folders.pop()
        for name in [it.basename for it in folder.readdir()]:
            file = _child(folder, name)
            if name in _BUILD_FILES or name.endswith(".bzl"):
                fail("%s is a file for Bazel, which a package can't have" % file)
            if file.is_dir:
                folders.append((path + "/" + name, file))
            elif name.endswith(_SOURCES):
                found[path + "/" + name] = file
    fail("%s has more than %d folders" % (crate, _MOST_FOLDERS))

def _quoted(what, text):
    """The text as a string of a build file. It has nothing that could end that string."""
    if type(text) != "string" or [it for it in text.elems() if it < " " or it in "\"\\"]:
        fail("%s has to be text without quotes, backslashes and control characters, not %s" % (what, repr(text)))
    return '"%s"' % text

def _dep(what, name, crates, library):
    _quoted(what, name)
    if name in crates:
        return "//" + name
    if name in library:
        return str(Label("//library/" + name))
    fail("%s names `%s`, which is neither a crate of its package nor of Rattle's library" % (what, name))

def _setting(what, key, value, crates, library):
    what = "`%s` of %s" % (key, what)
    if type(value) != _SETTINGS[key]:
        fail("%s has to be a%s, not %s" % (what, {"bool": " boolean", "int": " whole number", "list": " list"}[_SETTINGS[key]], repr(value)))
    if type(value) == "list":
        if key in ["deps", "test_deps"]:
            value = [_dep(what, it, crates, library) for it in value]
        return "[%s]" % ", ".join([_quoted(what, it) for it in value])
    if type(value) == "int" and (value < 1 or value > _MOST):
        fail("%s has to be from 1 to %d, not %d" % (what, _MOST, value))
    return str(value)

def _package_impl(rctx):
    package = rctx.path(rctx.attr.program).dirname.get_child(rctx.attr.path).realpath
    if not package.get_child(_MANIFEST).exists:
        fail("the package `%s` has no %s in %s" % (rctx.attr.package, _MANIFEST, package))
    file = _child(package, _MANIFEST)
    manifest = _read(rctx, file)

    _check_keys(str(file), manifest, ["crates", "name", "version"], ["rattle"])
    for key, expected in {"name": rctx.attr.package, "version": rctx.attr.version}.items():
        if manifest[key] != expected:
            fail("%s has the %s %s, but %s asks for %s" % (file, key, manifest[key], rctx.attr.program, expected))
    _quoted("`rattle` of %s" % file, manifest.get("rattle", ""))

    crates, library = manifest["crates"], _library(rctx)
    if type(crates) != "dict" or not crates:
        fail("`crates` of %s has to be an object with at least one crate" % file)
    for name, crate in crates.items():
        what = "the crate `%s` of %s" % (name, file)
        if name != manifest["name"] and not name.startswith(manifest["name"] + "_") or not _consists_of(name, _LETTERS + _DIGITS + "_"):
            fail("%s has to be named `%s`, or `%s_` and more lowercase letters, digits and underscores" % (what, manifest["name"], manifest["name"]))
        _check_keys(what, crate, ["path"], _SETTINGS.keys())

        for path, source in _sources(_crate_folder(what, package, crate["path"])).items():
            rctx.symlink(source, name + "/" + path)
        settings = {key: _setting(what, key, crate[key], crates, library) for key in sorted(crate) if key != "path"}
        lines = ["    %s = %s," % it for it in ({"name": _quoted(what, name)} | settings).items()]
        rctx.file(name + "/BUILD.bazel", _BUILD.format(attributes = "\n".join(lines), rules = Label(":rules.bzl")), executable = False)

_package = repository_rule(
    implementation = _package_impl,
    attrs = {
        "package": attr.string(doc = "Its name.", mandatory = True),
        "path": attr.string(doc = "Its folder, from that of the program's manifest.", mandatory = True),
        "program": attr.label(doc = "The program's manifest.", mandatory = True),
        "version": attr.string(doc = "The version that the program asks for.", mandatory = True),
    },
)

def _buzztail_impl(mctx):
    files = []
    for module in mctx.modules:
        # Another module's choice of packages would be one more thing to trust.
        if module.tags.from_file and not module.is_root:
            fail("the module `%s` uses Buzztail, but only the program's own module can" % module.name)
        files += [it.file for it in module.tags.from_file]
    if len(files) > 1:
        fail("a program has one %s, so use `buzztail.from_file` once" % _MANIFEST)

    library = _library(mctx)
    for file in files:
        manifest = _read(mctx, file)
        _check_keys(str(file), manifest, ["packages"])
        if type(manifest["packages"]) != "dict":
            fail("`packages` of %s has to be an object" % file)
        for name, package in manifest["packages"].items():
            what = "the package `%s` of %s" % (name, file)
            if name[:1] not in _LETTERS.elems() or not _consists_of(name, _LETTERS + _DIGITS):
                fail("%s needs a name of lowercase letters and digits that starts with a letter" % what)
            if name in library:
                fail("%s has the name of a crate in Rattle's library" % what)
            _check_keys(what, package, ["path", "version"])
            _check_version(what, package["version"])
            _quoted("`path` of %s" % what, package["path"])
            _package(name = name, package = name, path = package["path"], program = file, version = package["version"])

    # It depends on these files alone, so the lock file needs no copy of it.
    return mctx.extension_metadata(reproducible = True)

buzztail = module_extension(
    doc = "Makes a repository of each package that a program's buzztail.json lists, with its crates at `@PACKAGE//CRATE`.",
    implementation = _buzztail_impl,
    tag_classes = {
        "from_file": tag_class(attrs = {"file": attr.label(doc = "The program's buzztail.json.", mandatory = True)}),
    },
)
