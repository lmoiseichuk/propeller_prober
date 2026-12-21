#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The setup's tests: tools/setup_host.py's rules, each on a case whose answer is known.

    python3 -B -m unittest tools/test_setup_host.py                 # from the repository's root
    uv run --locked python -B -m unittest tools/test_setup_host.py  # with the libraries, which
                                                                    # the MOSQITO test needs

Its rules are pure functions, tested on tables: which computers uv.lock has libraries for, read
again from uv.lock's own wheels; how uv was installed and how each kind is updated; the line that
installs uv on each system, with curl, wget or neither; uv's failures in plain words, each ending in
the command to run, a downloaded copy never told a git command; matplotlib's folder that cannot be
written; the libraries named in pyproject.toml, read with tomllib and without it; the environment
uv's commands get. Then the script itself: written in the syntax of Python 3.6 and checking the
version first, so that an older Python gets the uv advice; with no uv on the PATH and an empty
home folder, the line that installs uv; with --check-only, the checks passing and nothing written.
The documents name the commands the setup prints. The tests that need uv, the libraries or an old
Python skip, with their reason, where those are missing.
"""
import ast
import contextlib
import http.server
import io
import os
import re
import shutil
import ssl
import subprocess
import sys
import tempfile
import threading
import unittest
import urllib.error
import warnings
from unittest import mock

TOOLS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)
import setup_host  # noqa: E402  (this folder's, loaded after the path is set)
from setup_host import Words  # noqa: E402

SCRIPT = os.path.join(TOOLS, "setup_host.py")


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as file:
        return file.read()


def printed(function, *arguments):
    """What `function` prints, and what it returns."""
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        result = function(*arguments)
    return output.getvalue(), result


class TheScriptsPython(unittest.TestCase):
    """Written for an old Python to read, and checking the version before anything else."""

    def test_the_inline_metadata_asks_for_no_library(self):
        # PEP 723: `uv run` then runs the script in an environment of its own, without syncing the
        # project, which is the script's own job.
        source = read("tools", "setup_host.py")
        block = re.search(r"(?m)^# /// script$\n((?:^#(?: .*)?$\n)+)^# ///$", source)
        self.assertIsNotNone(block)
        self.assertIn('# requires-python = ">=3.10"', block.group(1))
        self.assertIn("# dependencies = []", block.group(1))

    def test_its_syntax_is_python_3_6s(self):
        # ast's feature_version reads the source as that Python's parser would, as far as it can:
        # 3.13 and later reach down to 3.7 only.
        oldest = (3, 6) if sys.version_info < (3, 13) else (3, 7)
        ast.parse(read("tools", "setup_host.py"), feature_version=oldest)
        # What feature_version does not refuse: a walrus, a match, parenthesised context managers.
        source = read("tools", "setup_host.py")
        self.assertNotRegex(source, r":=")
        self.assertNotRegex(source, r"(?m)^\s*match\s+\S.*:\s*$")
        self.assertNotRegex(source, r"(?m)^\s*with\s*\(")

    def test_it_imports_only_what_python_3_6_has(self):
        tree = ast.parse(read("tools", "setup_host.py"))
        top = set()
        for node in tree.body:
            if isinstance(node, ast.Import):
                top.update(alias.name for alias in node.names)
            elif isinstance(node, ast.ImportFrom):
                top.add(node.module)
        self.assertLessEqual(top, {"argparse", "glob", "json", "ntpath", "os", "platform", "re", "shutil",
                                   "struct", "subprocess", "sys", "tempfile", "time"})

    def test_an_old_python_gets_the_uv_advice_and_status_1(self):
        nowhere = lambda name: None  # noqa: E731
        said, ready = printed(setup_host.check_python, (3, 8, 20), "Linux", "/home/student", {}, nowhere,
                              lambda path: False)
        self.assertFalse(ready)
        self.assertIn("3.8.20", said)
        self.assertIn("astral.sh/uv/install.sh", said)
        self.assertEqual(said.strip().splitlines()[-1].strip(), setup_host.SETUP_COMMAND)
        # With uv installed, the advice is to run the setup through it.
        said, ready = printed(setup_host.check_python, (3, 9, 2), "Linux", "/home/student", {},
                              lambda name: "/usr/bin/uv" if name == "uv" else None, lambda path: False)
        self.assertFalse(ready)
        self.assertNotIn("install.sh", said)
        self.assertEqual(said.strip().splitlines()[-1].strip(), setup_host.SETUP_COMMAND)
        said, ready = printed(setup_host.check_python, (3, 10, 0), "Linux", "/home/student", {}, nowhere,
                              lambda path: False)
        self.assertTrue(ready)
        self.assertEqual(said, "")

    def test_an_old_python_runs_it_to_the_advice(self):
        """The script run by a Python older than 3.10, with no uv to be found: the install line,
        then the setup's command, and status 1. `uv python install 3.8 --no-bin` gives one."""
        uv = shutil.which("uv")
        if uv is None:
            self.skipTest("uv is not installed: it finds an old Python")
        old = None
        for version in ("3.8", "3.9"):
            found = subprocess.run([uv, "python", "find", version], stdout=subprocess.PIPE,
                                   stderr=subprocess.DEVNULL, universal_newlines=True, encoding="utf-8")
            if found.returncode == 0 and found.stdout.strip():
                old = found.stdout.strip()
                break
        if old is None:
            self.skipTest("no Python 3.8 or 3.9: `uv python install 3.8 --no-bin` installs one")
        with tempfile.TemporaryDirectory() as home:
            completed = subprocess.run([old, "-B", SCRIPT, "--check-only"], env=without_uv(home),
                                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, encoding="utf-8")
        self.assertEqual(completed.returncode, 1, completed.stdout)
        self.assertIn("the setup and the analyzer need 3.10 or later", completed.stdout)
        self.assertRegex(completed.stdout, r"astral\.sh/uv/install\.(sh|ps1)")
        self.assertEqual(completed.stdout.strip().splitlines()[-1].strip(), setup_host.SETUP_COMMAND)


def without_uv(home):
    """An environment with an empty home folder and a PATH that finds no uv (nor curl or wget)."""
    environment = {name: value for name, value in os.environ.items()
                   if name not in ("UV", "UV_INSTALL_DIR", "XDG_BIN_HOME", "VIRTUAL_ENV", "PIPX_HOME")}
    environment.update(HOME=home, USERPROFILE=home, LOCALAPPDATA=home, APPDATA=home, PATH=home)
    return environment


class Advice(unittest.TestCase):

    def test_words_as_they_are_commands_indented(self):
        said, _ = printed(setup_host.advise, [Words("Install it:"), "curl -LsSf x | sh", Words("Then:"), "uv run x"])
        self.assertEqual(said, "Install it:\n    curl -LsSf x | sh\nThen:\n    uv run x\n")

    def test_a_steps_line(self):
        said, _ = printed(setup_host.say, "uv", "FIX", "not installed")
        self.assertEqual(said, "uv          FIX      not installed\n")


class Computers(unittest.TestCase):
    """Which computers uv.lock has every library for."""

    CASES = [
        # (system, machine, bits, libc, macOS, ready)
        ("Linux", "x86_64", 64, ("glibc", "2.41"), "", True),
        ("Linux", "x86_64", 64, ("glibc", "2.27"), "", True),       # Ubuntu 18.04
        ("Linux", "x86_64", 64, ("glibc", "2.26"), "", False),
        ("Linux", "x86_64", 64, ("glibc", "2.17"), "", False),      # CentOS 7
        ("Linux", "aarch64", 64, ("glibc", "2.36"), "", True),      # Raspberry Pi OS, 64-bit
        ("Linux", "aarch64", 32, ("glibc", "2.36"), "", False),     # its 32-bit edition, 64-bit kernel
        ("Linux", "armv7l", 32, ("glibc", "2.36"), "", False),
        ("Linux", "i686", 32, ("glibc", "2.31"), "", False),
        ("Linux", "x86_64", 64, ("musl", "1.2.4"), "", True),       # Alpine
        ("Linux", "aarch64", 64, ("musl", "1.2.4"), "", False),
        ("Linux", "x86_64", 64, ("", ""), "", True),
        ("Linux", "ppc64le", 64, ("glibc", "2.35"), "", False),
        ("Darwin", "arm64", 64, ("", ""), "14.5", True),
        ("Darwin", "arm64", 64, ("", ""), "12.0", True),
        ("Darwin", "arm64", 64, ("", ""), "11.7.10", False),
        ("Darwin", "x86_64", 64, ("", ""), "10.15.7", True),
        ("Darwin", "x86_64", 64, ("", ""), "10.14.6", False),
        ("Windows", "AMD64", 64, ("", ""), "", True),
        ("Windows", "AMD64", 32, ("", ""), "", True),               # a 32-bit Python: uv brings a 64-bit one
        ("Windows", "ARM64", 64, ("", ""), "", True),
        ("Windows", "x86", 32, ("", ""), "", False),
        ("FreeBSD", "amd64", 64, ("", ""), "", False),
    ]

    def test_the_table(self):
        for system, machine, bits, libc, mac, ready in self.CASES:
            with self.subTest(system=system, machine=machine, bits=bits, libc=libc, mac=mac):
                verdict, words = setup_host.platform_verdict(system, machine, bits, libc, mac)
                self.assertEqual(verdict, ready, words)
                self.assertTrue(words)

    def test_a_32_bit_system_is_named_as_one(self):
        for machine in ("i686", "armv7l", "x86"):
            _, words = setup_host.platform_verdict("Linux", machine, 32, ("glibc", "2.36"), "")
            self.assertIn("32-bit", words)

    def test_the_constants_are_uv_locks(self):
        """GLIBC_AT_LEAST, MACOS_AT_LEAST, MUSL_PROCESSORS and Windows on ARM, worked out again
        from the platform tags of the wheels uv.lock pins for Python 3.13."""
        try:
            import tomllib
        except ImportError:
            self.skipTest("Python 3.10 has no tomllib to read uv.lock with")
        with open(os.path.join(ROOT, "uv.lock"), "rb") as file:
            lock = tomllib.load(file)
        needs = wheel_needs(lock, (3, 13))
        for key in (("glibc", "x86_64"), ("glibc", "arm64"), ("macos", "x86_64"), ("macos", "arm64")):
            self.assertNotIn(None, needs[key], key)
        self.assertEqual(max(needs["glibc", "x86_64"]), setup_host.GLIBC_AT_LEAST)
        self.assertEqual(max(needs["glibc", "arm64"]), setup_host.GLIBC_AT_LEAST)
        for processor, least in setup_host.MACOS_AT_LEAST.items():
            self.assertEqual(max(needs["macos", processor]), least, processor)
        musl = tuple(processor for processor in ("x86_64", "arm64") if None not in needs["musl", processor])
        self.assertEqual(musl, setup_host.MUSL_PROCESSORS)
        self.assertNotIn(None, needs["windows", "x86_64"])
        self.assertNotIn(None, needs["windows", "arm64"])
        self.assertIn(None, needs["windows", "x86"])  # no 32-bit Windows: scipy has no wheel for it


def marker_holds(marker, version):
    """Whether a resolution marker of uv.lock's shape, `python_full_version >= '3.12'` and the like
    joined by `and`, holds for the Python `version`; a marker of any other kind is taken to hold."""
    for clause in marker.split(" and "):
        match = re.fullmatch(r"\s*python_full_version\s*(>=|<=|==|!=|<|>)\s*'([0-9.*]+)'\s*", clause)
        if match is None:
            continue
        operator, text = match.groups()
        if text.endswith(".*"):
            prefix = tuple(int(part) for part in text[:-2].split("."))
            equal = version[:len(prefix)] == prefix
            if (operator == "==") != equal:
                return False
            continue
        other = tuple(int(part) for part in text.split("."))
        mine = version[:len(other)]
        holds = {">=": mine >= other, "<=": mine <= other, "==": mine == other, "!=": mine != other,
                 "<": mine < other, ">": mine > other}[operator]
        if not holds:
            return False
    return True


def wheel_needs(lock, version):
    """{(platform, processor): [each package's least version there, None where it has no wheel]},
    over the packages uv.lock pins for `version`, each package's wheels for that Python or for any."""
    tag = "cp%d%d" % version[:2]
    needs = {}
    for key in [("glibc", "x86_64"), ("glibc", "arm64"), ("musl", "x86_64"), ("musl", "arm64"),
                ("macos", "x86_64"), ("macos", "arm64"), ("windows", "x86_64"), ("windows", "arm64"),
                ("windows", "x86")]:
        needs[key] = []
    for package in lock["package"]:
        if package.get("source", {}).get("virtual") or package.get("source", {}).get("editable"):
            continue
        markers = package.get("resolution-markers")
        if markers and not any(marker_holds(marker, version) for marker in markers):
            continue
        found = {key: [] for key in needs}
        pure = False
        for wheel in package.get("wheels", []):
            name = wheel["url"].rsplit("/", 1)[1][:-len(".whl")]
            python, abi, platforms = name.split("-")[-3:]
            if platforms == "any":
                pure = True
                continue
            # This Python's own wheels, or the stable ABI's; never a free-threaded build's (cp313t).
            if not (abi == "abi3" or (tag in python.split(".") and abi in (tag, "none"))):
                continue
            for platform_tag in platforms.split("."):
                match = re.fullmatch(r"(manylinux|musllinux)_(\d+)_(\d+)_(x86_64|aarch64)", platform_tag)
                legacy = re.fullmatch(r"manylinux(2014|2010|1)_(x86_64|aarch64)", platform_tag)
                mac = re.fullmatch(r"macosx_(\d+)_(\d+)_(x86_64|arm64|universal2)", platform_tag)
                if match:
                    kind = "glibc" if match.group(1) == "manylinux" else "musl"
                    processor = "arm64" if match.group(4) == "aarch64" else "x86_64"
                    found[kind, processor].append((int(match.group(2)), int(match.group(3))))
                elif legacy:
                    least = {"2014": (2, 17), "2010": (2, 12), "1": (2, 5)}[legacy.group(1)]
                    processor = "arm64" if legacy.group(2) == "aarch64" else "x86_64"
                    found["glibc", processor].append(least)
                elif mac:
                    processors = ("x86_64", "arm64") if mac.group(3) == "universal2" else (mac.group(3),)
                    for processor in processors:
                        found["macos", processor].append((int(mac.group(1)), int(mac.group(2))))
                elif platform_tag in ("win_amd64", "win_arm64", "win32"):
                    processor = {"win_amd64": "x86_64", "win_arm64": "arm64", "win32": "x86"}[platform_tag]
                    found["windows", processor].append(())
        if pure:
            continue
        for key, versions in found.items():
            needs[key].append(min(versions) if versions else None)
    return needs


class Uv(unittest.TestCase):
    """uv found, how it was installed, how that kind is updated, and how it is installed."""

    def test_where_it_is_found(self):
        home = os.path.join(os.sep, "home", "student")
        local = os.path.join(home, ".local", "bin", "uv")
        everywhere = lambda path: True  # noqa: E731
        nowhere = lambda name: None  # noqa: E731
        # uv running the script names itself in UV, which wins even over the PATH.
        self.assertEqual(setup_host.find_uv("Linux", home, {"UV": "/opt/uv"}, lambda name: "/usr/bin/uv",
                                            everywhere), ("/opt/uv", "UV"))
        self.assertEqual(setup_host.find_uv("Linux", home, {}, lambda name: "/usr/bin/uv", everywhere),
                         ("/usr/bin/uv", "PATH"))
        # Installed, but this terminal does not find it yet.
        self.assertEqual(setup_host.find_uv("Linux", home, {}, nowhere, lambda path: path == local),
                         (local, "elsewhere"))
        self.assertEqual(setup_host.find_uv("Linux", home, {}, nowhere, lambda path: False), (None, None))
        windows = os.path.join(home, ".local", "bin", "uv.exe")
        self.assertEqual(setup_host.find_uv("Windows", home, {}, nowhere, lambda path: path == windows),
                         (windows, "elsewhere"))

    def test_the_line_that_makes_this_terminal_find_it(self):
        # The installer's env file beside uv, by $HOME as the installer prints it; else its folder
        # added to PATH; on Windows, PowerShell's line.
        home = "/home/student"
        with_env = lambda path: path == "/home/student/.local/bin/env"  # noqa: E731
        self.assertEqual(setup_host.path_command("Linux", "/home/student/.local/bin/uv", home, with_env),
                         'source "$HOME/.local/bin/env"')
        self.assertEqual(setup_host.path_command("Darwin", "/home/student/.local/bin/uv", home + "/", with_env),
                         'source "$HOME/.local/bin/env"')
        self.assertEqual(setup_host.path_command("Linux", "/home/student/.cargo/bin/uv", home, with_env),
                         'export PATH="$HOME/.cargo/bin:$PATH"')
        self.assertEqual(setup_host.path_command("Linux", "/home/student2/bin/uv", home, with_env),
                         'export PATH="/home/student2/bin:$PATH"')
        self.assertEqual(setup_host.path_command("Windows", "C:\\Users\\s\\.local\\bin\\uv.exe", "C:\\Users\\s",
                                                 with_env), '$env:Path = "C:\\Users\\s\\.local\\bin;$env:Path"')

    def test_how_it_was_installed(self):
        with tempfile.TemporaryDirectory() as home:
            local_bin = os.path.join(home, ".local", "bin")
            uv = os.path.join(local_bin, "uv")

            def method(uv_path, real_path, environ=None, files=()):
                exists = lambda pattern: any(  # noqa: E731
                    re.fullmatch(re.escape(pattern).replace(r"\*", ".*"), name) for name in files)
                return setup_host.uv_install_method(uv_path, real_path, home, environ or {}, exists)

            pipx = os.path.join(home, ".local", "share", "pipx", "venvs", "uv", "bin", "uv")
            self.assertEqual(method(uv, pipx), "pipx")
            # pipx on Windows copies uv.exe into ~/.local/bin, and keeps its environment.
            self.assertEqual(method(uv + ".exe", uv + ".exe", files=[os.path.join(home, "pipx", "venvs", "uv")]),
                             "pipx")
            self.assertEqual(method("/snap/bin/uv", "/usr/bin/snap"), "snap")
            self.assertEqual(method("/opt/homebrew/bin/uv", "/opt/homebrew/Cellar/uv/0.13.17/bin/uv"), "homebrew")
            self.assertEqual(method("C:\\Users\\s\\AppData\\Local\\Microsoft\\WinGet\\Links\\uv.exe",
                                    "C:\\Users\\s\\AppData\\Local\\Microsoft\\WinGet\\Packages\\astral-sh.uv\\uv.exe"),
                             "winget")
            self.assertEqual(method("C:\\Users\\s\\scoop\\shims\\uv.exe", "C:\\Users\\s\\scoop\\apps\\uv\\current\\uv.exe"),
                             "scoop")
            # pip --user: the program in ~/.local/bin, the package in ~/.local/lib/python3.x.
            dist_info = os.path.join(home, ".local", "lib", "python3.12", "site-packages", "uv-0.13.17.dist-info")
            self.assertEqual(method(uv, uv, files=[dist_info]), "pip")
            receipt = os.path.join(home, ".config", "uv", "uv-receipt.json")
            self.assertEqual(method(uv, uv, files=[receipt]), "installer")
            # No receipt and nothing else: the installer's own place.
            self.assertEqual(method(uv, uv), "installer")
            cargo = os.path.join(home, ".cargo", "bin", "uv")
            self.assertEqual(method(cargo, cargo), "cargo")
            self.assertEqual(method(cargo, cargo, files=[receipt]), "installer")
            self.assertEqual(method("/usr/bin/uv", "/usr/bin/uv"), "unknown")

    def test_each_kind_is_updated_its_own_way(self):
        # `uv self update` works for the installer's uv alone: pipx's, pip's and snap's refuse it.
        update = lambda method, system="Linux": setup_host.uv_update_command(  # noqa: E731
            method, "/x/bin/uv", system, True, False, ["debian"], lambda path: False)
        self.assertEqual(update("installer"), ["uv self update"])
        self.assertEqual(update("pipx"), ["pipx upgrade uv"])
        self.assertEqual(update("pip"), ["python3 -m pip install --user --upgrade uv"])
        self.assertEqual(update("snap"), ["sudo snap refresh astral-uv"])
        self.assertEqual(update("homebrew"), ["brew upgrade uv"])
        self.assertEqual(update("winget", "Windows"), ["winget upgrade --id astral-sh.uv -e"])
        self.assertEqual(update("scoop", "Windows"), ["scoop update uv"])
        self.assertEqual(update("cargo"), ["cargo install --locked uv"])
        self.assertEqual(update("unknown"), ["curl -LsSf https://astral.sh/uv/install.sh | sh"])
        for method in ("pipx", "pip", "snap", "homebrew", "winget", "scoop", "cargo", "unknown"):
            self.assertNotIn("uv self update", update(method))
        # pip's uv in a virtual environment: that environment's own pip.
        self.assertEqual(setup_host.uv_update_command("pip", "/venv/bin/uv", "Linux", True, False, [],
                                                      lambda path: path == os.path.join("/venv/bin", "python")),
                         [os.path.join("/venv/bin", "python") + " -m pip install --upgrade uv"])

    def test_the_line_that_installs_it(self):
        def lines(system, curl, wget, ids=()):
            return setup_host.uv_install_lines(system, curl, wget, list(ids))

        windows = lines("Windows", False, False)
        self.assertEqual(windows[0], setup_host.INSTALLER_WINDOWS)
        self.assertIn("powershell", windows[0])
        for system in ("Linux", "Darwin"):
            self.assertEqual(lines(system, True, True)[0], "curl -LsSf https://astral.sh/uv/install.sh | sh")
            self.assertNotIn("powershell", " ".join(lines(system, True, True)))
        # Ubuntu's desktop has wget and no curl.
        self.assertEqual(lines("Linux", False, True)[0], "wget -qO- https://astral.sh/uv/install.sh | sh")
        self.assertEqual(lines("Linux", False, False, ["ubuntu", "debian"])[:2],
                         ["sudo apt install curl", "curl -LsSf https://astral.sh/uv/install.sh | sh"])
        self.assertEqual(lines("Linux", False, False, ["fedora"])[0], "sudo dnf install curl")
        self.assertIsInstance(lines("Linux", False, False, ["gentoo"])[0], Words)
        for case in (windows, lines("Linux", True, False), lines("Linux", False, True), lines("Darwin", True, False)):
            self.assertEqual(case[-1], setup_host.SETUP_COMMAND)
            self.assertIsInstance(case[-2], Words)
            self.assertNotIsInstance(case[-1], Words)
        self.assertIn("source $HOME/.local/bin/env", lines("Linux", True, False)[-2])
        self.assertNotIn("source", windows[-2])

    def test_versions(self):
        self.assertEqual(setup_host.version_tuple("uv 0.13.17 (x86_64-unknown-linux-gnu)"), (0, 13, 17))
        self.assertEqual(setup_host.version_tuple("uv 0.4.20"), (0, 4, 20))
        self.assertEqual(setup_host.version_tuple("2.41"), (2, 41))
        self.assertEqual(setup_host.version_tuple("nothing"), ())
        # 0.4.19 knows only a test release of Python 3.13; 0.3 cannot read uv.lock at all.
        self.assertLess((0, 4, 19), setup_host.MINIMUM_UV)
        self.assertLessEqual(setup_host.MINIMUM_UV, (0, 4, 20))
        self.assertLess((0, 3, 0), setup_host.MINIMUM_UV)

    def test_distributions(self):
        text = 'PRETTY_NAME="Ubuntu 24.04.1 LTS"\nID=ubuntu\nID_LIKE=debian\n'
        self.assertEqual(setup_host.distribution_ids(text), ["ubuntu", "debian"])
        self.assertEqual(setup_host.package_install_command(["ubuntu", "debian"], "git"), "sudo apt install git")
        self.assertEqual(setup_host.package_install_command(['"rhel', "fedora"], "git"), "sudo dnf install git")
        self.assertIsNone(setup_host.package_install_command(["gentoo"], "git"))


class UvsFailures(unittest.TestCase):
    """uv's words, as uv 0.13.17 prints them, into the setup's plain ones."""

    CHANGED_ONLINE = ("Resolved 31 packages in 503ms\nerror: The lockfile at `uv.lock` needs to be updated, but "
                      "`--locked` was provided.\n  cause: Requirements for `propeller-prober-host-tools==0.2.0` "
                      "differ; added: requests>=2\n\nhint: To update the lockfile, run `uv lock`.\n")
    CHANGED_OFFLINE = ("  ╰─▶ Because there is no version of requests==2.34.1 and only the following versions of "
                       "requests are available:\n          And because your project depends on requests>=2, we can "
                       "conclude that your project's requirements are unsatisfiable.\n\nhint: Packages were "
                       "unavailable because the network was disabled. When the network is disabled, registry "
                       "packages may only be read from the cache.\n")
    REQUIRED = ("error: Required uv version `>=99.0` does not match the running version `0.13.17`. Update `uv` by "
                "running `uv self update`.\n")
    UNREADABLE = ("Failed to parse lockfile; ignoring locked requirements: TOML parse error at line 1154, column 1\n"
                  "data did not match any variant of untagged enum SourceWire\nerror: Unable to find lockfile at "
                  "`uv.lock`. To create a lockfile, run `uv lock` or `uv sync`.\n")
    OFFLINE_DOWNLOAD = ("error: Failed to download `scipy==1.18.1`\n  cause: Network connectivity is disabled, but "
                        "the requested data wasn't found in the cache: https://files.pythonhosted.org/x.whl\n")
    NO_NETWORK = ("error: Failed to fetch: `https://pypi.org/simple/numpy/`\n  Caused by: error sending request for "
                  "url\n  Caused by: client error (Connect)\n  Caused by: dns error: failed to lookup address "
                  "information: Temporary failure in name resolution\n")
    NO_PYTHON = ("error: No interpreter found for Python 3.13 in managed installations or search path\n\nhint: A "
                 "managed Python download is available for Python 3.13, but uv is set to offline mode\n")
    NO_WHEEL = ("error: Distribution `scipy==1.18.1 @ registry+https://pypi.org/simple` can't be installed because "
                "it doesn't have a source distribution or wheel for the current platform\n")
    NO_DOWNLOAD = "error: No download found for request: cpython-3.13-freebsd-x86_64-none\n"
    FULL = "error: Failed to install: numpy\n  Caused by: No space left on device (os error 28)\n"
    DENIED = "error: failed to create directory `/repo/.venv`: Permission denied (os error 13)\n"

    def kind(self, output, clone=True, offline_check=False):
        kind, words, lines = setup_host.uv_failure_words(output, clone, ["pipx upgrade uv"], offline_check)
        self.assertTrue(words)
        return kind, lines

    def test_each_failure_its_words(self):
        cases = [(self.CHANGED_ONLINE, "changed"), (self.REQUIRED, "old_uv"), (self.UNREADABLE, "old_uv"),
                 (self.OFFLINE_DOWNLOAD, "network"), (self.NO_NETWORK, "network"), (self.NO_PYTHON, "network"),
                 (self.NO_WHEEL, "unsupported"), (self.NO_DOWNLOAD, "unsupported"), (self.FULL, "disk"),
                 (self.DENIED, "permission"), ("error: something new\n", "other")]
        for output, expected in cases:
            with self.subTest(expected=expected, output=output[:40]):
                self.assertEqual(self.kind(output)[0], expected)

    def test_a_changed_file_offline_is_a_changed_file(self):
        # Offline, uv cannot resolve the library pyproject.toml gained: the lock check's failure.
        self.assertEqual(self.kind(self.CHANGED_OFFLINE, offline_check=True)[0], "changed")
        self.assertEqual(self.kind(self.OFFLINE_DOWNLOAD, offline_check=True)[0], "changed")
        self.assertNotEqual(self.kind(self.CHANGED_OFFLINE, offline_check=False)[0], "changed")

    def test_a_clone_is_told_git_a_download_never(self):
        _, clone = self.kind(self.CHANGED_ONLINE, clone=True)
        self.assertIn("git checkout -- pyproject.toml uv.lock", clone)
        self.assertIn("git status", clone)
        for output in (self.CHANGED_ONLINE, self.CHANGED_OFFLINE, self.REQUIRED, self.NO_NETWORK, self.FULL):
            _, download = self.kind(output, clone=False, offline_check=True)
            self.assertFalse([line for line in download if "git " in line], download)
        self.assertTrue([line for line in self.kind(self.CHANGED_ONLINE, clone=False)[1] if "new copy" in line])

    def test_an_old_uv_is_updated_its_own_way(self):
        for output in (self.REQUIRED, self.UNREADABLE):
            _, lines = self.kind(output)
            self.assertIn("pipx upgrade uv", lines)
            self.assertNotIn("uv self update", lines)

    def test_every_advice_ends_in_the_command_to_run(self):
        for output in (self.CHANGED_ONLINE, self.CHANGED_OFFLINE, self.REQUIRED, self.UNREADABLE, self.NO_NETWORK,
                       self.NO_PYTHON, self.FULL, self.DENIED, "error: something new\n"):
            for clone in (True, False):
                kind, lines = self.kind(output, clone=clone)
                with self.subTest(kind=kind, clone=clone):
                    self.assertEqual(lines[-1], setup_host.SETUP_COMMAND)
                    self.assertNotIsInstance(lines[-1], Words)
        # An unsupported computer has no command to run: words alone.
        _, lines = self.kind(self.NO_WHEEL)
        self.assertTrue(all(isinstance(line, Words) for line in lines))

    def test_no_internet_names_the_stands_wi_fi(self):
        _, lines = self.kind(self.NO_NETWORK)
        self.assertIn("the stand's Wi-Fi has none", lines[0])

    #: A network that inspects encrypted connections, as uv 0.13.17 words it.
    CERTIFICATE = ("error: Request failed after 3 retries\n  Caused by: error sending request for url "
                   "(https://pypi.org/simple/numpy/)\n  Caused by: client error (Connect)\n  Caused by: invalid peer "
                   "certificate: UnknownIssuer\n")

    def test_a_network_with_a_certificate_of_its_own(self):
        # Before the network's words the same output holds: the setup again with the computer's
        # certificates, in the variable this uv reads, never the no-internet words.
        unix = setup_host.certificates_command("Linux", "UV_SYSTEM_CERTS")
        self.assertEqual(unix, "UV_SYSTEM_CERTS=1 " + setup_host.SETUP_COMMAND)
        kind, words, lines = setup_host.uv_failure_words(self.CERTIFICATE, True, ["uv self update"], certificates=unix)
        self.assertEqual((kind, lines[-1]), ("certificate", unix))
        self.assertIn("certificate of its own", words)
        self.assertFalse([line for line in lines if "Wi-Fi" in line])
        # Its default, the newer variable's Unix line; an older uv's variable on Windows.
        self.assertEqual(self.kind(self.CERTIFICATE), ("certificate", lines))
        self.assertEqual(setup_host.certificates_command("Windows", "UV_NATIVE_TLS"),
                         '$env:UV_NATIVE_TLS = "1"; ' + setup_host.SETUP_COMMAND)
        # The variable set already: another network, not the same line again.
        kind, _, lines = setup_host.uv_failure_words(self.CERTIFICATE, True, ["uv self update"], certificates="")
        self.assertEqual((kind, lines[-1]), ("certificate", setup_host.SETUP_COMMAND))
        self.assertIn("another network", lines[0])


class Matplotlib(unittest.TestCase):
    """matplotlib's folder that cannot be written, from its own warning."""

    NEW = ("Matplotlib created a temporary cache directory at /tmp/matplotlib-dove16r0 because there was an issue "
           "with the default path (/home/s/.config/matplotlib); it is highly recommended to set the MPLCONFIGDIR "
           "environment variable to a writable directory")
    VARIABLE = ("Matplotlib created a temporary cache directory at /tmp/matplotlib-x because there was an issue with "
                "MPLCONFIGDIR (/ro/mpl); it is highly recommended to set the MPLCONFIGDIR environment variable")
    OLD = ("Matplotlib created a temporary cache directory at /tmp/matplotlib-y because the default path "
           "(/home/s/.cache/matplotlib) is not a writable directory; it is highly recommended")

    def test_the_folder_and_its_fix(self):
        words, lines = setup_host.matplotlib_cache_words(self.NEW, "Linux")
        self.assertIn("/home/s/.config/matplotlib", words)
        self.assertEqual(lines[-1], 'sudo chown -R "$USER" "/home/s/.config/matplotlib"')
        words, lines = setup_host.matplotlib_cache_words(self.OLD, "Darwin")
        self.assertEqual(lines[-1], 'sudo chown -R "$USER" "/home/s/.cache/matplotlib"')
        # A folder not made yet: its nearest folder that exists is the one to own.
        _, lines = setup_host.matplotlib_cache_words(self.NEW, "Linux", lambda path: "/home/s/.config")
        self.assertEqual(lines[-1], 'sudo chown -R "$USER" "/home/s/.config"')
        # A name with a space stays one argument, quoted.
        _, lines = setup_host.matplotlib_cache_words(self.NEW.replace("/home/s/", "/home/s t/"), "Linux")
        self.assertEqual(lines[-1], 'sudo chown -R "$USER" "/home/s t/.config/matplotlib"')
        words, lines = setup_host.matplotlib_cache_words(self.VARIABLE, "Linux")
        self.assertIn("MPLCONFIGDIR", words)
        self.assertEqual(lines[-1], "unset MPLCONFIGDIR")
        _, lines = setup_host.matplotlib_cache_words(self.NEW, "Windows")
        self.assertTrue(all(isinstance(line, Words) for line in lines))
        self.assertIsNone(setup_host.matplotlib_cache_words("Matplotlib is building the font cache", "Linux"))


class TheProject(unittest.TestCase):
    """What the setup reads of pyproject.toml, and what its child commands get."""

    def test_every_library_is_imported_mosqito_among_them(self):
        modules = setup_host.dependency_modules(read("pyproject.toml"))
        self.assertEqual(modules, [("numpy", "numpy"), ("scipy", "scipy"), ("matplotlib", "matplotlib"),
                                   ("mosqito", "mosqito")])

    def test_its_own_reading_is_tomllibs(self):
        text = read("pyproject.toml")
        self.assertEqual(setup_host.dependency_names(text, use_tomllib=False), ["numpy", "scipy", "matplotlib", "mosqito"])
        sample = ('[project]\nname = "x"  # [not a table]\ndependencies = [\n    "PyYAML >= 6",  # a comment\n'
                  "    'scikit-learn',\n]\n\n[tool.uv]\nconstraint-dependencies = [\"pyuff<2.5.4\"]\n")
        self.assertEqual(setup_host.dependency_names(sample, use_tomllib=False), ["PyYAML", "scikit-learn"])
        self.assertEqual(setup_host.dependency_modules(sample), [("PyYAML", "yaml"), ("scikit-learn", "sklearn")])
        one_line = '[project]\ndependencies = ["numpy>=1", "scipy"]\n'
        self.assertEqual(setup_host.dependency_names(one_line, use_tomllib=False), ["numpy", "scipy"])

    def test_the_child_environment(self):
        given = {"VIRTUAL_ENV": "/cache/script-env", "PATH": "/usr/bin", "HOME": "/home/s"}
        child = setup_host.child_environment(given)
        self.assertNotIn("VIRTUAL_ENV", child)
        self.assertEqual(child["PATH"], "/usr/bin")
        self.assertEqual(child["MPLBACKEND"], "Agg")
        self.assertIn("VIRTUAL_ENV", given)  # the setup's own environment left as it was

    def test_the_pyuff_bound_keeps_three_sets(self):
        # pyuff held at 2.5.3, so that uv.lock keeps one set for 3.10, one for 3.11, one for 3.12 on.
        self.assertIn('constraint-dependencies = ["pyuff>=2.5.3,<2.5.4"]', read("pyproject.toml"))
        lock = read("uv.lock")
        self.assertEqual(re.findall(r'(?m)^name = "pyuff"\nversion = "([^"]+)"', lock), ["2.5.3"])
        self.assertEqual(re.findall(r'(?m)^name = "mosqito"\nversion = "([^"]+)"', lock), ["1.2.1"])
        markers = re.search(r"(?ms)^resolution-markers = \[\n(.*?)^\]", lock).group(1)
        self.assertEqual(len(markers.strip().splitlines()), 3)


class Places(unittest.TestCase):

    def test_cloud_folders(self):
        self.assertEqual(setup_host.cloud_folder("C:\\Users\\s\\OneDrive\\Documents\\propeller_prober"), "OneDrive")
        self.assertEqual(setup_host.cloud_folder("/Users/s/Library/Mobile Documents/com~apple~CloudDocs/p"),
                         "iCloud Drive")
        self.assertEqual(setup_host.cloud_folder("/home/s/Dropbox/p"), "Dropbox")
        self.assertEqual(setup_host.cloud_folder("G:\\My Drive\\Google Drive\\p"), "Google Drive")
        self.assertIsNone(setup_host.cloud_folder("/home/s/src/propeller_prober"))

    def test_wsl(self):
        self.assertTrue(setup_host.is_wsl("5.15.167.4-microsoft-standard-WSL2"))
        self.assertFalse(setup_host.is_wsl("6.12.116+deb13-amd64"))

    def test_the_command_that_opens_a_report(self):
        self.assertEqual(setup_host.open_command("Linux", False, "/a/report.html"), 'xdg-open "/a/report.html"')
        self.assertEqual(setup_host.open_command("Darwin", False, "/a/report.html"), 'open "/a/report.html"')
        self.assertEqual(setup_host.open_command("Windows", False, "C:\\a\\report.html"), 'explorer "C:\\a\\report.html"')
        self.assertIn("explorer.exe", setup_host.open_command("Linux", True, "/a/report.html"))


class Network(unittest.TestCase):
    """The package index answering, a captive portal answering in its place, and nothing at all."""

    @classmethod
    def setUpClass(cls):
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):  # noqa: N802  (http.server's name)
                if self.path == "/missing":
                    self.send_error(404)
                    return
                body = b"<a href='numpy-2.5.5.whl'>numpy</a>" if self.path == "/index" else b"<form>log in</form>"
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *arguments):
                pass

        cls.server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.base = "http://127.0.0.1:%d" % cls.server.server_address[1]

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()

    def setUp(self):
        # Straight to the local server, whatever proxy the computer names.
        patcher = mock.patch.dict(os.environ, {"NO_PROXY": "*", "no_proxy": "*"})
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_answers(self):
        self.assertIs(setup_host.reachable(self.base + "/index", expect="numpy"), True)
        self.assertEqual(setup_host.reachable(self.base + "/portal", expect="numpy"), "portal")
        # Any answer at all, even "not found", is a host that answers.
        self.assertIs(setup_host.reachable(self.base + "/missing"), True)
        self.assertIs(setup_host.reachable(self.base + "/missing", expect="numpy"), False)

    def test_nothing_answers(self):
        with mock.patch("urllib.request.urlopen", side_effect=urllib.error.URLError(OSError(101, "unreachable"))):
            self.assertIs(setup_host.reachable("https://pypi.org/simple/numpy/", expect="numpy"), False)
        with mock.patch("urllib.request.urlopen", side_effect=TimeoutError("timed out")):
            self.assertIs(setup_host.reachable("https://pypi.org/simple/numpy/", expect="numpy"), False)

    def test_a_certificate_this_python_cannot_check_is_an_answer(self):
        with mock.patch("urllib.request.urlopen",
                        side_effect=urllib.error.URLError(ssl.SSLCertVerificationError("unable to get issuer"))):
            self.assertIs(setup_host.reachable("https://pypi.org/simple/numpy/", expect="numpy"), True)


class Mosqito(unittest.TestCase):
    """The proof's known answer, ISO 532-1's 1 sone at 1 kHz and 40 dB SPL."""

    def test_the_verdict(self):
        self.assertTrue(setup_host.loudness_verdict(1.006))
        self.assertTrue(setup_host.loudness_verdict(0.985))
        self.assertFalse(setup_host.loudness_verdict(0.793))  # the √2 left out: 3 dB low
        self.assertFalse(setup_host.loudness_verdict(1.03))
        self.assertFalse(setup_host.loudness_verdict(None))

    def test_the_check_run_here(self):
        """The program the setup runs in the project's environment, run in this one."""
        try:
            import mosqito  # noqa: F401
        except ImportError:
            self.skipTest("MOSQITO is not installed here: run the tests through `uv run --locked`")
        output = io.StringIO()
        # MOSQITO's pyuff sets warnings.simplefilter("default") as it is imported: kept to this test.
        with contextlib.redirect_stdout(output), warnings.catch_warnings():
            exec("MODULES = [('numpy', 'numpy'), ('mosqito', 'mosqito')]\n" + setup_host.LIBRARIES_CHECK, {})
        import json
        line = [line for line in output.getvalue().splitlines() if line.startswith("SETUP_RESULT ")]
        self.assertEqual(len(line), 1, output.getvalue())
        result = json.loads(line[0][len("SETUP_RESULT "):])
        self.assertEqual(result["failed"], {})
        self.assertEqual(set(result["versions"]), {"numpy", "mosqito"})
        self.assertAlmostEqual(result["sone"], 1.0, delta=0.02)


class TheScript(unittest.TestCase):
    """The script itself, run as a student runs it."""

    def test_no_uv_gives_the_line_that_installs_it(self):
        """A computer where uv was never installed: an empty home folder and a PATH without uv."""
        with tempfile.TemporaryDirectory() as home:
            outside = [place for place in setup_host.uv_default_places(setup_host.platform.system(), home,
                                                                       without_uv(home))
                       if not place.startswith(home) and os.path.isfile(place)]
            if outside:
                self.skipTest("uv is installed where every user finds it: " + ", ".join(outside))
            completed = subprocess.run([sys.executable, "-B", SCRIPT, "--check-only"], env=without_uv(home),
                                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, encoding="utf-8")
            left = os.listdir(home)
        self.assertEqual(completed.returncode, 1, completed.stdout)
        self.assertRegex(completed.stdout, r"(?m)^uv +FIX +not installed")
        self.assertRegex(completed.stdout, r"astral\.sh/uv/install\.(sh|ps1)")
        self.assertEqual(completed.stdout.strip().splitlines()[-1].strip(), setup_host.SETUP_COMMAND)
        self.assertEqual(left, [])

    def test_check_only_passes_and_writes_nothing_here(self):
        uv = shutil.which("uv")
        if uv is None:
            self.skipTest("uv is not installed")
        if 'resolution-mode = "lowest-direct"' in read("uv.lock"):
            # `uv run --resolution lowest-direct` wrote uv.lock again, for the oldest libraries: the
            # setup then says, rightly, that the lock no longer matches pyproject.toml.
            self.skipTest("uv.lock was written again for the oldest libraries (lowest-direct)")
        before = snapshot(ROOT)
        with tempfile.TemporaryDirectory() as place:
            environment = dict(os.environ, UV_PROJECT_ENVIRONMENT=os.path.join(place, "environment"))
            environment.pop("VIRTUAL_ENV", None)
            completed = subprocess.run([sys.executable, "-B", SCRIPT, "--check-only"], env=environment, cwd=ROOT,
                                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, encoding="utf-8")
            made = os.listdir(place)
        self.assertEqual(completed.returncode, 0, completed.stdout)
        self.assertIn("Checks passed", completed.stdout)
        for label in ("Python", "Repository", "uv", "System", "Disk", "Folder", "Lock"):
            self.assertRegex(completed.stdout, r"(?m)^%s +(ok|warning|note) " % label)
        self.assertNotIn("FIX", completed.stdout)
        self.assertEqual(made, [])
        self.assertEqual(snapshot(ROOT), before)

    def test_a_terminal_that_does_not_find_uv_is_given_the_line_that_does(self):
        """uv installed where this terminal's PATH does not reach, as in a terminal opened before the
        installer ran: the line that makes it find uv, under the warning and again before the command
        at the end, which would fail without it."""
        uv = shutil.which("uv")
        if uv is None:
            self.skipTest("uv is not installed")
        if 'resolution-mode = "lowest-direct"' in read("uv.lock"):
            self.skipTest("uv.lock was written again for the oldest libraries (lowest-direct)")
        with tempfile.TemporaryDirectory() as place:
            installed = os.path.join(place, "bin")
            os.makedirs(installed)
            copy = os.path.join(installed, os.path.basename(uv))
            try:
                os.symlink(os.path.realpath(uv), copy)
            except (OSError, NotImplementedError):
                shutil.copy2(uv, copy)
            # The installer's file beside it, which adds its folder to PATH.
            open(os.path.join(installed, "env"), "w", encoding="utf-8").close()
            environment = {name: value for name, value in os.environ.items()
                           if name not in ("UV", "VIRTUAL_ENV", "XDG_BIN_HOME")}
            environment.update(UV_INSTALL_DIR=installed, UV_PROJECT_ENVIRONMENT=os.path.join(place, "environment"),
                               PATH=os.pathsep.join(folder for folder in os.environ.get("PATH", "").split(os.pathsep)
                                                    if not os.path.isfile(os.path.join(folder, os.path.basename(uv)))))
            completed = subprocess.run([sys.executable, "-B", SCRIPT, "--check-only"], env=environment, cwd=ROOT,
                                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, encoding="utf-8")
            line = setup_host.path_command(setup_host.platform.system(), copy, os.path.expanduser("~"), os.path.isfile)
        self.assertEqual(completed.returncode, 0, completed.stdout)
        self.assertRegex(completed.stdout, r"(?m)^uv +warning .*this terminal does not find it yet")
        lines = [text.strip() for text in completed.stdout.strip().splitlines()]
        self.assertEqual(lines.count(line), 2, completed.stdout)
        self.assertEqual(lines[-2:], [line, setup_host.SETUP_COMMAND])

    def test_an_unknown_option_is_status_2(self):
        completed = subprocess.run([sys.executable, "-B", SCRIPT, "--no-such-option"], stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, universal_newlines=True, encoding="utf-8")
        self.assertEqual(completed.returncode, 2)


def snapshot(root):
    """What the setup could leave in the repository: the names at its root, where uv would make
    .venv, and in tools/, where Python would make __pycache__, with pyproject.toml's and uv.lock's
    bytes, which uv would rewrite."""
    found = {"root": sorted(os.listdir(root)), "tools": sorted(os.listdir(os.path.join(root, "tools")))}
    for name in ("pyproject.toml", "uv.lock"):
        with open(os.path.join(root, name), "rb") as file:
            found[name] = file.read()
    return found


class Documents(unittest.TestCase):
    """The commands the documents give are the ones the setup prints."""

    def test_the_commands(self):
        for document in (("README.md",), ("doc", "operator.md")):
            text = read(*document)
            with self.subTest(document="/".join(document)):
                self.assertIn(setup_host.SETUP_COMMAND, text)
                self.assertIn(setup_host.ANALYZE_COMMAND.split(" <pack.zip>")[0], text)
                self.assertIn(setup_host.INSTALLER_WINDOWS, text)
                self.assertIn("curl -LsSf " + setup_host.INSTALLER_UNIX + " | sh", text)
                self.assertIn("wget -qO- " + setup_host.INSTALLER_UNIX + " | sh", text)


if __name__ == "__main__":
    unittest.main()
