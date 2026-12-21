#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///

"""Make this computer ready for the analyzer: check it, install the libraries, prove they work.

    uv run --python 3.13 tools/setup_host.py               # check, install, prove: "Ready."
    uv run --python 3.13 tools/setup_host.py --check-only  # the checks alone: nothing installed
    uv run --python 3.13 tools/setup_host.py --keep        # keep the proof's report to look at
    python3 tools/setup_host.py                            # where uv is not installed yet

doc/operator.md says when to run it, README.md ("The analyzer on any computer") what it installs.
It needs the internet once, for the first install; after that the analyzer runs without it, as on
the stand's Wi-Fi. Each step prints one line: what it checked, `ok`, `note`, `warning` or `FIX`,
and the result. At the first FIX it stops, says what is wrong in plain words, and its last line is
the exact command to run next. The steps:

1. **Python**: the Python running this script, 3.10 or later; an older one gets the uv advice;
2. **Repository**: pyproject.toml, uv.lock and the tools beside this script, and whether this copy
   is a git clone or a downloaded copy, which decides how it is updated;
3. **uv**: found where uv runs this script from (its variable `UV`), on PATH or where its
   installers put it; its version, at least MINIMUM_UV, and how it was installed, which decides
   how it is updated;
4. **git**, for a clone only: a downloaded copy is updated by downloading it again;
5. **System**: a 64-bit Linux, macOS or Windows new enough for the libraries uv.lock pins;
6. **Disk**: room for the libraries, uv's downloads and the packs;
7. **Folder**: a warning when the repository lies in a folder a cloud service synchronises;
8. **Lock**: pyproject.toml and uv.lock agree, checked by uv without the network;
9. **Network**, when something is still to download: the package index answers, and, without a
   Python 3.13 on the computer, the place uv downloads Python from;
10. **Install**: `uv sync --locked --python 3.13`, uv's own lines shown, its failures put into
    plain words;
11. **Libraries**: every library of pyproject.toml imported in the installed environment, with its
    version, and matplotlib's font list built now rather than during the first analysis;
12. **MOSQITO**: its stationary loudness of a 2 s, 1 kHz tone at 40 dB SPL, which ISO 532-1 makes
    1 sone, within 2 %;
13. **Proof**: tools/fake_experiment.py writes an experiment and its base into a temporary folder,
    and tools/analyze.py analyses their pack there, without the network, as on the stand.

`--check-only` runs steps 1 to 8 and says whether the libraries are installed: it installs nothing,
proves nothing and uses no network. It writes nothing in the repository, and nothing outside uv's
own cache.

**Its Python.** It is written in the syntax of Python 3.6 and checks the version before anything
else, so that an old python3, as Ubuntu 20.04's 3.8, prints the advice to use uv instead of failing
on a newer syntax; past that check it needs 3.10, the oldest the analyzer runs on. The header above,
PEP 723's inline metadata, makes `uv run` run it in an environment of its own, without the
project's libraries and without touching the project's environment: it needs the standard library
alone, and it is what installs the libraries.

Exit status: 0 ready, or with --check-only every check passed; 1 something to fix, which the last
lines say; 2 a command-line mistake.
"""
# Only modules Python 3.6 has: the version check runs on an old Python too.
import argparse
import glob
import json
import ntpath
import os
import platform
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

# --- what the checks hold to ------------------------------------------------------------------------

#: The oldest Python this script and the analyzer run on: pyproject.toml's requires-python.
MINIMUM_PYTHON = (3, 10)

#: The Python every command of the setup and of doc/operator.md asks uv for, so that every computer
#: runs the same set of uv.lock's libraries. uv takes the computer's own Python 3.13 when there is
#: one, and otherwise downloads one, once.
TOOLS_PYTHON = "3.13"

#: The oldest uv checked to work here: 0.4.0 is the first that reads uv.lock with `--locked` (0.3.0
#: cannot read it at all), and 0.4.20 the first that downloads a Python 3.13 that is not a test
#: release. Check again whenever a newer uv renews uv.lock.
MINIMUM_UV = (0, 4, 20)

#: What the libraries uv.lock pins for Python 3.13 need, by their wheels' platform tags: glibc 2.27
#: or later on x86-64 and on 64-bit ARM; musl on x86-64 (matplotlib has no wheel for musl on ARM);
#: macOS 12 or later on Apple silicon and 10.15 or later on Intel (scipy's); Windows on x86-64 and
#: on ARM. No 32-bit system: scipy has no wheel for one. tools/test_setup_host.py works these out
#: from uv.lock again, so that a renewed lock cannot leave them behind.
GLIBC_AT_LEAST = (2, 27)
MACOS_AT_LEAST = {"arm64": (12, 0), "x86_64": (10, 15)}
MUSL_PROCESSORS = ("x86_64",)

#: platform.machine()'s names for the two 64-bit processors there are wheels for, on any system.
PROCESSORS = {
    "x86_64": "x86_64", "amd64": "x86_64", "x64": "x86_64",
    "aarch64": "arm64", "arm64": "arm64",
}

#: Free space wanted where the repository and uv's files are, in bytes: the environment takes
#: about 250 MB, uv's downloads and its Python about as much again, and a pack about 103 MB a sweep.
DISK_AT_LEAST = 1 << 30

#: And in the temporary folder, for the proof's fake experiments, their pack and its analysis.
PROOF_DISK_AT_LEAST = 200 << 20

#: The proof's known answer: ISO 532-1's reference, 1 sone for 1 kHz at 40 dB SPL, within 2 %.
REFERENCE_SONE = 1.0
REFERENCE_TOLERANCE = 0.02

#: The files a whole copy of the repository has, as the setup uses them, each by its folders' names.
REPOSITORY_FILES = (("pyproject.toml",), ("uv.lock",), ("tools", "analyze.py"), ("tools", "fake_experiment.py"))

#: A distribution whose module has another name; none of pyproject.toml's has today.
IMPORT_NAMES = {"pillow": "PIL", "pyyaml": "yaml", "scikit-learn": "sklearn"}

#: Parts of a path that a cloud service synchronises, with the service's name.
CLOUD_FOLDERS = (("onedrive", "OneDrive"), ("dropbox", "Dropbox"), ("icloud drive", "iCloud Drive"),
                 ("mobile documents", "iCloud Drive"), ("google drive", "Google Drive"),
                 ("googledrive", "Google Drive"))

INSTALLER_UNIX = "https://astral.sh/uv/install.sh"
INSTALLER_WINDOWS = 'powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"'
PACKAGE_INDEX = "https://pypi.org/simple/numpy/"
NETWORK_TIMEOUT_S = 5

SETUP_COMMAND = "uv run --python " + TOOLS_PYTHON + " tools/setup_host.py"
ANALYZE_COMMAND = "uv run --locked --python " + TOOLS_PYTHON + " tools/analyze.py <pack.zip> --open"


# --- what runs on any Python 3 (3.6's syntax and library: the version check needs it) -------------

class Words(str):
    """A line of advice in plain words, printed as it is; any other line of advice is a command,
    printed indented so that it stands out to be copied."""


def say(label, status, text):
    """A step's line: what was checked, its verdict, and the result."""
    print("{:<11} {:<8} {}".format(label, status, text))
    sys.stdout.flush()


def advise(lines):
    for line in lines:
        print(line if isinstance(line, Words) else "    " + line)
    sys.stdout.flush()


def is_wsl(release):
    """Linux inside Windows (WSL), whose kernel release names Microsoft."""
    return "microsoft" in release.lower()


def distribution_ids(os_release_text):
    """A Linux's own id and the ids it is like, from /etc/os-release: ["ubuntu", "debian"]."""
    ids = []
    for line in os_release_text.splitlines():
        key, _, value = line.partition("=")
        if key in ("ID", "ID_LIKE"):
            ids.extend(value.strip().strip('"').strip("'").lower().split())
    return ids


def read_distribution_ids():
    try:
        with open("/etc/os-release", encoding="utf-8") as file:
            return distribution_ids(file.read())
    except OSError:
        return []


def package_install_command(ids, package):
    """The command that installs a system package on this Linux, or None when not known."""
    known = (("debian", "sudo apt install "), ("ubuntu", "sudo apt install "),
             ("fedora", "sudo dnf install "), ("rhel", "sudo dnf install "),
             ("centos", "sudo dnf install "), ("arch", "sudo pacman -S "),
             ("suse", "sudo zypper install "), ("opensuse", "sudo zypper install "),
             ("alpine", "sudo apk add "))
    for name, command in known:
        if name in ids:
            return command + package
    return None


def uv_installer_lines(system, have_curl, have_wget, ids):
    """The commands that install uv with its own installer, for this system."""
    if system == "Windows":
        return [INSTALLER_WINDOWS]
    if have_curl:
        return ["curl -LsSf " + INSTALLER_UNIX + " | sh"]
    if have_wget:
        return ["wget -qO- " + INSTALLER_UNIX + " | sh"]
    # Ubuntu's desktop has wget and its server image curl; the installer needs one of them.
    install = package_install_command(ids, "curl")
    first = install if install else Words("Install curl with your system's package manager, then:")
    return [first, "curl -LsSf " + INSTALLER_UNIX + " | sh"]


def uv_install_lines(system, have_curl, have_wget, ids):
    """How to install uv, then run the setup again: the last line is that command."""
    if system == "Windows":
        after = Words("Then close this terminal, open a new one, and run the setup again:")
    else:
        after = Words("Then open a new terminal (or run: source $HOME/.local/bin/env), "
                      "and run the setup again:")
    return uv_installer_lines(system, have_curl, have_wget, ids) + [after, SETUP_COMMAND]


def uv_default_places(system, home, environ):
    """Where uv's installers put uv: its own installer (~/.local/bin, ~/.cargo/bin before uv 0.5),
    pipx (~/.local/bin too), snap, Homebrew, winget and scoop."""
    places = []
    executable = "uv.exe" if system == "Windows" else "uv"
    for variable in ("UV_INSTALL_DIR", "XDG_BIN_HOME"):
        if environ.get(variable):
            places.append(os.path.join(environ[variable], executable))
    if home:
        places.append(os.path.join(home, ".local", "bin", executable))
        places.append(os.path.join(home, ".cargo", "bin", executable))
    if system == "Windows":
        if environ.get("LOCALAPPDATA"):
            places.append(os.path.join(environ["LOCALAPPDATA"], "Microsoft", "WinGet", "Links", executable))
        if home:
            places.append(os.path.join(home, "scoop", "shims", executable))
    elif system == "Darwin":
        places += ["/opt/homebrew/bin/uv", "/usr/local/bin/uv"]
    else:
        places += ["/snap/bin/uv", "/home/linuxbrew/.linuxbrew/bin/uv", "/usr/local/bin/uv"]
    return places


def find_uv(system, home, environ, which, isfile):
    """uv's path and where it was found: "UV" when uv runs this script (it names itself in the
    variable UV, even with an empty PATH), "PATH", or "elsewhere", an installer's place this
    terminal does not search until a new one is opened. (None, None) when there is none."""
    named = environ.get("UV")
    if named and isfile(named):
        return named, "UV"
    on_path = which("uv")
    if on_path:
        return on_path, "PATH"
    for place in uv_default_places(system, home, environ):
        if isfile(place):
            return place, "elsewhere"
    return None, None


def path_command(system, uv_path, home, isfile):
    """The command that makes this terminal find a uv it does not find yet, as one installed in a
    terminal opened before the installer changed PATH: the installer's own `env` file beside uv,
    which adds its folder to PATH, else that folder added by hand; on Windows, PowerShell's line."""
    if system == "Windows":
        # ntpath: Windows' own way with a path, on any system, so that the tests read it too.
        return '$env:Path = "{};$env:Path"'.format(ntpath.dirname(uv_path))
    folder = os.path.dirname(uv_path)
    shown = folder
    if home:
        home = home.rstrip("/")
        if folder == home or folder.startswith(home + "/"):
            # $HOME, as the installer prints it, so that the line reads the same for everyone.
            shown = "$HOME" + folder[len(home):]
    if isfile(os.path.join(folder, "env")):
        return 'source "{}/env"'.format(shown)
    return 'export PATH="{}:$PATH"'.format(shown)


def check_python(version, system, home, environ, which, isfile):
    """Step 1, on any Python 3: True when this Python runs the rest; otherwise it says to run the
    setup through uv, which brings its own Python, and how to install uv when it is missing."""
    if tuple(version[:2]) >= MINIMUM_PYTHON:
        return True
    say("Python", "FIX", "{} runs this script: the setup and the analyzer need {} or later".format(
        ".".join(str(part) for part in version[:3]), ".".join(str(part) for part in MINIMUM_PYTHON)))
    uv, _ = find_uv(system, home, environ, which, isfile)
    if uv:
        advise([Words("uv is installed ({}) and brings a Python of its own: run the setup "
                      "through it:".format(uv)), SETUP_COMMAND])
    else:
        advise([Words("uv brings a Python of its own, and it is not installed. Install it:")]
               + uv_install_lines(system, which("curl"), which("wget"), read_distribution_ids()))
    return False


# --- the checks (Python 3.10 or later from here, still in 3.6's syntax) ----------------------------

def version_tuple(text):
    """(0, 13, 17) from "uv 0.13.17 (x86_64-unknown-linux-gnu)", (2, 41) from "2.41", () for none."""
    match = re.search(r"(\d+)\.(\d+)(?:\.(\d+))?", text)
    if match is None:
        return ()
    return tuple(int(part) for part in match.groups() if part is not None)


def dotted(numbers):
    return ".".join(str(number) for number in numbers)


def uv_install_method(uv_path, real_path, home, environ, exists):
    """How uv was installed, from where it lies: "installer" (astral.sh's, the README's line),
    "pipx", "pip", "snap", "homebrew", "winget", "scoop", "cargo" or "unknown". It decides how uv is
    updated. `exists` tests a path, or a glob pattern."""
    real = real_path.replace("\\", "/").lower()
    # snap's uv is /snap/bin/uv, a link to the snap program itself, /usr/bin/snap.
    if uv_path.startswith("/snap/") or real.startswith("/snap/"):
        return "snap"
    if "/pipx/" in real:
        return "pipx"
    if "/cellar/" in real or "/homebrew/" in real or "/linuxbrew/" in real:
        return "homebrew"
    if "/winget/" in real:
        return "winget"
    if "/scoop/" in real:
        return "scoop"
    # pip puts uv's program in the bin folder (Scripts on Windows) of a Python's prefix, and uv's
    # package in that prefix's site-packages.
    prefix = os.path.dirname(os.path.dirname(real_path))
    for pattern in (os.path.join(prefix, "lib", "python*", "site-packages", "uv-*.dist-info"),
                    os.path.join(prefix, "lib", "python", "site-packages", "uv-*.dist-info"),
                    os.path.join(prefix, "Lib", "site-packages", "uv-*.dist-info")):
        if exists(pattern):
            return "pipx" if "/pipx/" in prefix.replace("\\", "/").lower() else "pip"
    # pipx on Windows copies the program into ~/.local/bin rather than linking it there.
    pipx_homes = [environ["PIPX_HOME"]] if environ.get("PIPX_HOME") else []
    if home:
        pipx_homes += [os.path.join(home, ".local", "share", "pipx"), os.path.join(home, ".local", "pipx"),
                       os.path.join(home, "pipx")]
    for pipx_home in pipx_homes:
        if exists(os.path.join(pipx_home, "venvs", "uv")):
            return "pipx"
    # The installer leaves a receipt, which `uv self update` reads.
    receipts = [os.path.join(environ[variable], "uv", "uv-receipt.json")
                for variable in ("XDG_CONFIG_HOME", "LOCALAPPDATA", "APPDATA") if environ.get(variable)]
    if home:
        receipts.append(os.path.join(home, ".config", "uv", "uv-receipt.json"))
    for receipt in receipts:
        if exists(receipt):
            return "installer"
    if home:
        if os.path.dirname(uv_path) == os.path.join(home, ".cargo", "bin"):
            return "cargo"
        if os.path.dirname(uv_path) == os.path.join(home, ".local", "bin"):
            return "installer"
    return "unknown"


def uv_update_command(method, uv_path, system, have_curl, have_wget, ids, isfile):
    """The commands that update uv installed by `method`: `uv self update` works for the
    installer's uv alone, and fails for the others."""
    if method == "installer":
        return ["uv self update"]
    if method == "pipx":
        return ["pipx upgrade uv"]
    if method == "pip":
        python = os.path.join(os.path.dirname(uv_path), "python.exe" if system == "Windows" else "python")
        if isfile(python):
            return [python + " -m pip install --upgrade uv"]
        return ["python3 -m pip install --user --upgrade uv"]
    if method == "snap":
        return ["sudo snap refresh astral-uv"]
    if method == "homebrew":
        return ["brew upgrade uv"]
    if method == "winget":
        return ["winget upgrade --id astral-sh.uv -e"]
    if method == "scoop":
        return ["scoop update uv"]
    if method == "cargo":
        return ["cargo install --locked uv"]
    # Not known: the installer, which puts the newest uv in its own place.
    return uv_installer_lines(system, have_curl, have_wget, ids)


def platform_verdict(system, machine, python_bits, libc, mac_version):
    """(True, what this computer is) when uv.lock has every library for it, else (False, why not).
    `libc` is ("glibc", "2.41"), ("musl", "1.2.4") or ("", "") as found, `mac_version` "14.5"."""
    processor = PROCESSORS.get(machine.lower())
    if processor is None:
        if re.match(r"^(i[3-6]86|x86|arm|armv[5-8]l?|armhf)$", machine.lower()):
            return False, ("a 32-bit system ({}): scipy, which the analyzer needs, has no libraries "
                           "for one".format(machine))
        return False, ("a {} processor: the analyzer's libraries have no prebuilt files for "
                       "it".format(machine))
    if system == "Linux":
        # A 64-bit processor may run a 32-bit Linux, as Raspberry Pi OS's 32-bit edition does.
        if python_bits != 64:
            return False, ("a 32-bit Linux on a 64-bit processor ({}): scipy has no libraries for "
                           "one; install the system's 64-bit edition".format(machine))
        name, version = libc
        if name == "glibc":
            found = version_tuple(version)
            if found and found < GLIBC_AT_LEAST:
                return False, ("glibc {}: the libraries need {} or later, a Linux from 2018 or later "
                               "(Ubuntu 18.04, Debian 10)".format(version, dotted(GLIBC_AT_LEAST)))
            return True, "Linux on {}, glibc {}".format(processor, version)
        if name == "musl":
            if processor not in MUSL_PROCESSORS:
                return False, ("musl on {}: matplotlib has no prebuilt files for it; use a Linux "
                               "with glibc".format(processor))
            return True, "Linux on {}, musl {}".format(processor, version)
        return True, "Linux on {}, its C library not recognised: the install will tell".format(processor)
    if system == "Darwin":
        least = MACOS_AT_LEAST[processor]
        found = version_tuple(mac_version)
        kind = "Apple silicon" if processor == "arm64" else "Intel"
        if found and found < least:
            return False, "macOS {} on {}: the libraries need macOS {} or later there".format(
                mac_version, kind, dotted(least))
        return True, "macOS {} on {}".format(mac_version, kind)
    if system == "Windows":
        return True, "Windows on {}".format(processor)
    return False, "{}: uv.lock has libraries for Linux, macOS and Windows alone".format(system)


def c_library():
    """("glibc", "2.41"), ("musl", "1.2.4") or ("", ""): the C library the libraries link to."""
    try:
        name_and_version = os.confstr("CS_GNU_LIBC_VERSION")  # "glibc 2.41"; musl has none
    except (AttributeError, ValueError, OSError):
        name_and_version = None
    if name_and_version:
        name, _, version = name_and_version.partition(" ")
        return name, version
    loaders = glob.glob("/lib/ld-musl-*.so.1")
    if loaders:
        try:
            # musl's loader, run alone, prints its version on its standard error.
            run = subprocess.run([loaders[0]], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            return "musl", dotted(version_tuple(run.stdout.decode("utf-8", "replace"))) or "?"
        except OSError:
            return "musl", "?"
    return platform.libc_ver()


def cloud_folder(path):
    """The cloud service that synchronises `path`, by a part of its name, or None."""
    lowered = path.replace("\\", "/").lower()
    for part, service in CLOUD_FOLDERS:
        if part in lowered:
            return service
    return None


def dependency_names(pyproject_text, use_tomllib=True):
    """The distributions [project].dependencies names, in order: as tomllib reads them where
    Python has it (3.11 and later), else as this file reads the one shape pyproject.toml uses: a
    `dependencies = [` line in the [project] table, then quoted requirements without extras or
    markers, then `]`."""
    tomllib = None
    if use_tomllib:
        try:
            import tomllib  # Python 3.11 and later
        except ImportError:
            tomllib = None
    if tomllib is not None:
        requirements = tomllib.loads(pyproject_text).get("project", {}).get("dependencies", [])
    else:
        requirements = []
        table = None
        inside = False
        for line in pyproject_text.splitlines():
            stripped = line.split("#", 1)[0].strip()
            if not inside and stripped.startswith("["):
                table = stripped
                continue
            if not inside and table == "[project]" and re.match(r"dependencies\s*=\s*\[", stripped):
                inside = True
                stripped = stripped.split("[", 1)[1]
            if inside:
                requirements += re.findall(r"""["']([^"']+)["']""", stripped)
                if "]" in stripped:
                    inside = False
    names = []
    for requirement in requirements:
        match = re.match(r"\s*([A-Za-z0-9][A-Za-z0-9._-]*)", requirement)
        if match:
            names.append(match.group(1))
    return names


def dependency_modules(pyproject_text):
    """[(distribution, module to import)] for every dependency: ("mosqito", "mosqito")."""
    modules = []
    for name in dependency_names(pyproject_text):
        normal = re.sub(r"[-_.]+", "-", name).lower()
        modules.append((name, IMPORT_NAMES.get(normal, normal.replace("-", "_"))))
    return modules


def loudness_verdict(sone):
    """True when MOSQITO's loudness of the reference tone is 1 sone within 2 %: a pressure off by
    3 dB, a sine's peak taken for its RMS, gives about 0.8 sone."""
    return sone is not None and abs(sone - REFERENCE_SONE) <= REFERENCE_TOLERANCE * REFERENCE_SONE


def child_environment(environ):
    """The environment for uv's commands: this one without VIRTUAL_ENV, which `uv run` sets for this
    script's own environment and which uv would otherwise warn does not match the project's; and
    with matplotlib's Agg backend, which draws into files and needs no screen."""
    child = dict(environ)
    child.pop("VIRTUAL_ENV", None)
    child["MPLBACKEND"] = "Agg"
    return child


#: uv's words for a download that did not happen, lowercase.
NETWORK_WORDS = ("failed to fetch", "error sending request", "dns error", "failed to lookup address",
                 "could not connect", "tcp connect error", "connection refused", "network is unreachable",
                 "network unreachable", "timed out", "connection reset", "no such host",
                 "temporary failure in name resolution", "failed to download",
                 "but uv is set to offline mode", "network was disabled", "network connectivity is disabled")


def setup_again(words="Then run the setup again:"):
    return [Words(words), SETUP_COMMAND]


def unsupported_lines():
    return [Words("The analyzer needs a 64-bit computer with Linux (glibc {} or later), macOS {} or "
                  "later ({} on Intel), or Windows.".format(dotted(GLIBC_AT_LEAST),
                                                           dotted(MACOS_AT_LEAST["arm64"]),
                                                           dotted(MACOS_AT_LEAST["x86_64"])))]


def no_internet_lines():
    return setup_again("This computer has no internet now (the stand's Wi-Fi has none). Join a network "
                       "with internet, once, then run the setup again:")


#: uv's variables that make it trust the computer's own certificates, as a school's network that
#: inspects encrypted connections asks: the newer name first (uv 0.13 and later), then the older one,
#: which a newer uv still reads, with a warning.
CERTIFICATE_VARIABLES = ("UV_SYSTEM_CERTS", "UV_NATIVE_TLS")


def certificates_command(system, variable):
    """The setup's command run with uv trusting the computer's own certificates, `variable` the
    name this uv reads ([`CERTIFICATE_VARIABLES`]): a prefix in a Unix shell, a line of its own
    before it in PowerShell."""
    if system == "Windows":
        return '$env:{} = "1"; {}'.format(variable, SETUP_COMMAND)
    return "{}=1 {}".format(variable, SETUP_COMMAND)


def uv_failure_words(output, clone, update_command, offline_check=False,
                     certificates=certificates_command("Linux", CERTIFICATE_VARIABLES[0])):
    """What uv's failure means: (kind, plain words, the lines to follow, the last one a command).
    `clone` is True for a git clone, False for a downloaded copy, which gets no git command.
    `offline_check` is True for `uv lock --locked --offline`: uv checks an unchanged pair of
    pyproject.toml and uv.lock without the network, so a check that wanted the network was asked
    about a library uv.lock lacks, and the two files were changed. `certificates` is the setup's
    command with uv trusting the computer's certificates ([`certificates_command`]), or "" when it
    trusts them already."""
    text = output.lower()
    changed = ("needs to be updated, but `--locked` was provided" in text
               or "needs to be updated, but --locked" in text)
    if offline_check and ("network was disabled" in text or "offline mode" in text
                          or "network connectivity is disabled" in text):
        changed = True
    if changed:
        words = "this copy's pyproject.toml or uv.lock was changed, and no longer matches the libraries checked for it"
        if clone:
            lines = [Words("See what changed, then put the two files back as they were:"), "git status",
                     "git checkout -- pyproject.toml uv.lock"] + setup_again()
        else:
            lines = setup_again("Download a new copy of the repository (doc/operator.md, \"Get the "
                                "repository\"), then run the setup in it:")
        return "changed", words, lines
    if "required uv version" in text or "required-version" in text:
        return ("old_uv", "this uv is older than the repository asks for",
                [Words("Update it:")] + update_command + setup_again())
    if ("failed to parse `uv.lock`" in text or "failed to parse lockfile" in text
            or "unable to find lockfile" in text or "unsupported lockfile version" in text):
        return ("old_uv", "this uv cannot read uv.lock: it is too old",
                [Words("Update it:")] + update_command + setup_again())
    if "no space left on device" in text or "os error 28" in text or "not enough space" in text:
        return ("disk", "the disk is full",
                setup_again("Free some space (each pack is about 103 MB a sweep), then run the setup again:"))
    if ("permission denied" in text or "access is denied" in text or "read-only file system" in text
            or "os error 13" in text or "os error 30" in text):
        return ("permission", "uv could not write a file it needs, named above",
                setup_again("Keep the repository in a folder of your own, as your home folder, never "
                            "run the setup with sudo, and run it again:"))
    if "no download found" in text:
        return ("unsupported", "uv has no Python {} to download for this system".format(TOOLS_PYTHON),
                unsupported_lines())
    # Before the network's words, which the same failure holds ("error sending request"): a network
    # that inspects encrypted connections, as a school's may, answers with a certificate of its own,
    # which uv's own list does not hold ("invalid peer certificate: UnknownIssuer").
    if "certificate" in text or "unknownissuer" in text:
        words = "this network checks encrypted connections with a certificate of its own, which uv does not trust"
        if not certificates:
            return ("certificate", words, setup_again(
                "uv trusts this computer's own certificates already, and they do not hold it either: set up on "
                "another network, as at home, then run the setup again:"))
        return ("certificate", words, [Words("Run the setup with uv trusting this computer's own certificates, "
                                             "which hold the network's:"), certificates])
    for words in NETWORK_WORDS:
        if words in text:
            return "network", "uv could not download what it needs", no_internet_lines()
    if ("no solution found" in text or "matching platform tag" in text or "has no wheels" in text
            or "no usable wheels" in text or "wheel for the current platform" in text
            or "failed to build" in text):
        return ("unsupported", "the analyzer's libraries have no prebuilt files for this system",
                unsupported_lines())
    return ("other", "uv stopped with the error above",
            setup_again("Run the setup again; if it stops the same way, show these lines to whoever "
                        "looks after the stand:"))


def matplotlib_cache_words(output, system, nearest=lambda path: path):
    """When matplotlib could not write its folder and made a temporary one: the words and the lines
    that fix it, else None. Every analysis then builds matplotlib's font list again, seconds each.
    `nearest` gives a path's nearest folder that exists, the one to make writable."""
    if "Matplotlib created a temporary cache directory" not in output:
        return None
    match = re.search(r"(the default path|MPLCONFIGDIR) \((.*?)\)", output)
    if match and match.group(1) == "MPLCONFIGDIR":
        words = ("MPLCONFIGDIR names a folder matplotlib cannot write, {}, so every analysis starts "
                 "seconds slower".format(match.group(2)))
        if system == "Windows":
            return words, [Words("Point MPLCONFIGDIR at a folder of your own, or remove it from your "
                                 "environment's variables.")]
        return words, [Words("Point it at a folder of your own, or remove it:"), "unset MPLCONFIGDIR"]
    folder = match.group(2) if match else "a folder in your home folder"
    words = "matplotlib cannot write its folder, {}, so every analysis starts seconds slower".format(folder)
    if system == "Windows" or not match:
        return words, [Words("Make that folder yours to write, or set MPLCONFIGDIR to a folder you can "
                             "write.")]
    # Quoted, so that a folder whose name holds a space is one argument.
    return words, [Words("Make it yours (a command run with sudo may have left it to root):"),
                   'sudo chown -R "$USER" "{}"'.format(nearest(folder) or folder)]


def open_command(system, wsl, path):
    """The command that opens a file with the system's own program: a browser for an HTML file."""
    if system == "Windows":
        # Explorer opens a file with its own program, typed in PowerShell or in cmd alike.
        return 'explorer "{}"'.format(path)
    if system == "Darwin":
        return 'open "{}"'.format(path)
    if wsl:
        return 'explorer.exe "$(wslpath -w "{}")"'.format(path)
    return 'xdg-open "{}"'.format(path)


# --- running uv -------------------------------------------------------------------------------------

def run_quiet(command, root, environ):
    """A command's exit status and output, stdout and stderr together, shown to no one."""
    try:
        run = subprocess.run(command, cwd=root, env=environ, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT)
    except OSError as error:
        return 127, str(error)
    return run.returncode, run.stdout.decode("utf-8", "replace")


def run_shown(command, root, environ):
    """A command's exit status and output, each of its lines shown, indented, as it comes."""
    try:
        process = subprocess.Popen(command, cwd=root, env=environ, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT)
    except OSError as error:
        return 127, str(error)
    lines = []
    for raw in process.stdout:
        line = raw.decode("utf-8", "replace").rstrip("\r\n")
        print("    | " + line)
        sys.stdout.flush()
        lines.append(line)
    process.wait()
    return process.returncode, "\n".join(lines)


def show_tail(output, count):
    """The last lines of a command's output, which say why it failed."""
    for line in output.strip().splitlines()[-count:]:
        print("    | " + line)


def reachable(url, expect=None, timeout=NETWORK_TIMEOUT_S):
    """True when `url` answers, with `expect` in its first 400 kB if one is given; "portal" when it
    answers without it, a network's login page (a captive portal) answering in its place; False
    when nothing answers. A certificate this Python cannot check counts as an answer: uv checks
    certificates with its own list, which a Python uv installed may lack."""
    import ssl
    import urllib.error
    import urllib.request
    try:
        with urllib.request.urlopen(url, timeout=timeout) as response:
            body = response.read(400000)
    except urllib.error.HTTPError as error:
        error.close()  # an answer all the same, whose connection is let go
        return expect is None
    except urllib.error.URLError as error:
        return isinstance(error.reason, ssl.SSLError)
    except (OSError, ValueError):
        return False
    if expect is None or expect.encode("ascii") in body:
        return True
    return "portal"


def megabytes(count):
    if count >= 10 << 30:
        return "{:.0f} GB".format(count / (1 << 30))
    if count >= 1 << 30:
        return "{:.1f} GB".format(count / (1 << 30))
    return "{:.0f} MB".format(count / (1 << 20))


def existing(path):
    """`path`, or its nearest folder that exists: uv makes its own folders at the first install."""
    while not os.path.exists(path):
        parent = os.path.dirname(path)
        if parent == path:
            return None
        path = parent
    return path


#: Run in the project's environment, after a line `MODULES = [...]`: imports every library, keeps
#: its version, builds matplotlib's font list, and works out MOSQITO's loudness of the reference
#: tone, all printed as one line of JSON.
LIBRARIES_CHECK = r'''
import contextlib, importlib, importlib.metadata, io, json, warnings
import matplotlib
matplotlib.use("Agg")
result = {"versions": {}, "failed": {}, "sone": None, "mosqito": None}
for distribution, module in MODULES:
    try:
        importlib.import_module(module)
        result["versions"][distribution] = importlib.metadata.version(distribution)
    except Exception as error:
        result["failed"][distribution] = type(error).__name__ + ": " + str(error)
import matplotlib.pyplot  # matplotlib's font list, built once now and kept in its folder
try:
    import numpy
    from mosqito.sq_metrics import loudness_zwst
    rate = 48000
    seconds = numpy.arange(2 * rate) / rate
    # 40 dB SPL is 20 µPa × 10^(40/20) RMS, and a sine's peak √2 times its RMS.
    pascals = 20e-6 * 10 ** (40 / 20) * numpy.sqrt(2) * numpy.sin(2 * numpy.pi * 1000 * seconds)
    # MOSQITO prints its warnings with print(): kept off the line of JSON.
    with contextlib.redirect_stdout(io.StringIO()), warnings.catch_warnings():
        warnings.simplefilter("ignore")
        sone = loudness_zwst(pascals, rate, field_type="free")[0]
    result["sone"] = float(numpy.asarray(sone, dtype=float).reshape(-1)[0])
except Exception as error:
    result["mosqito"] = type(error).__name__ + ": " + str(error)
print("SETUP_RESULT " + json.dumps(result))
'''


# --- the steps --------------------------------------------------------------------------------------

class Setup:
    """The setup's state from step to step. Each step prints its line and returns 0, or prints its
    FIX with the advice and returns 1."""

    def __init__(self, options):
        self.options = options
        self.system = platform.system()
        self.wsl = self.system == "Linux" and is_wsl(platform.release())
        self.root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        self.environ = child_environment(os.environ)
        self.clone = os.path.exists(os.path.join(self.root, ".git"))  # a folder, or a worktree's file
        self.have_curl = shutil.which("curl") is not None
        self.have_wget = shutil.which("wget") is not None
        self.ids = read_distribution_ids() if self.system == "Linux" else []
        self.uv = None
        self.uv_update = []
        #: The command that makes this terminal find uv, when it does not yet; "" when it does.
        self.uv_not_on_path = ""
        self.installed = False
        self.offline = False

    def fail(self, label, text, lines):
        say(label, "FIX", text)
        advise(lines)
        return 1

    def uv_command(self, *arguments):
        return [self.uv] + list(arguments)

    def repository(self):
        # Named with `/` as git names them, on every system.
        missing = ["/".join(parts) for parts in REPOSITORY_FILES if not os.path.isfile(os.path.join(self.root, *parts))]
        kind = "a git clone" if self.clone else "a downloaded copy"
        if not missing:
            say("Repository", "ok", "{}, {}".format(self.root, kind))
            return 0
        if self.clone:
            lines = [Words("Put them back from git:"), "git checkout -- " + " ".join(missing)] + setup_again()
        else:
            lines = setup_again("Download a new copy of the repository (doc/operator.md, \"Get the "
                                "repository\"), then run the setup in it:")
        return self.fail("Repository", "{}, {}, lacks {}".format(self.root, kind, ", ".join(missing)), lines)

    def find_uv(self):
        home = os.path.expanduser("~")
        uv, found = find_uv(self.system, home, os.environ, shutil.which, os.path.isfile)
        if uv is None:
            return self.fail("uv", "not installed: uv brings Python and the analyzer's libraries",
                             [Words("Install it:")] + uv_install_lines(self.system, self.have_curl,
                                                                       self.have_wget, self.ids))
        self.uv = uv
        method = uv_install_method(uv, os.path.realpath(uv), home, os.environ,
                                   lambda pattern: bool(glob.glob(pattern)))
        self.uv_update = uv_update_command(method, uv, self.system, self.have_curl, self.have_wget,
                                           self.ids, os.path.isfile)
        how = {"installer": "its installer", "unknown": "an unknown way"}.get(method, method)
        status, output = run_quiet(self.uv_command("--version"), self.root, self.environ)
        version = version_tuple(output) if status == 0 else ()
        if not version:
            return self.fail("uv", "{} does not answer `uv --version`: {}".format(uv, output.strip()[:200]),
                             [Words("Install it again:")] + uv_install_lines(self.system, self.have_curl,
                                                                             self.have_wget, self.ids))
        if version < MINIMUM_UV:
            return self.fail("uv", "{} at {}, installed with {}: the repository needs {} or later".format(
                dotted(version), uv, how, dotted(MINIMUM_UV)),
                [Words("Update it:")] + self.uv_update + setup_again())
        if found == "elsewhere":
            # Found, but not by this terminal: the installer's change to PATH reaches new terminals.
            # The line that makes this one find it is given again before the commands at the end.
            self.uv_not_on_path = path_command(self.system, uv, home, os.path.isfile)
            say("uv", "warning", "{} at {}, installed with {}, but this terminal does not find it "
                "yet".format(dotted(version), uv, how))
            advise([Words("Open a new terminal before any uv command, or make this one find it:"),
                    self.uv_not_on_path])
            return 0
        say("uv", "ok", "{} at {}, installed with {}".format(dotted(version), uv, how))
        return 0

    def git(self):
        if not self.clone:
            say("git", "note", "not needed: this copy is a download, updated by downloading a new copy")
            return 0
        git = shutil.which("git")
        if git is None:
            if self.system == "Darwin":
                command = "xcode-select --install"
            elif self.system == "Windows":
                command = "winget install --id Git.Git -e"
            else:
                command = package_install_command(self.ids, "git")
            say("git", "warning", "not installed: this copy is a git clone, which git updates")
            if command:
                advise([Words("Install it before the next update:"), command])
            else:
                advise([Words("Install it with your system's package manager before the next update.")])
            return 0
        status, output = run_quiet([git, "--version"], self.root, self.environ)
        say("git", "ok", output.strip() if status == 0 else git)
        return 0

    def system_check(self):
        bits = struct.calcsize("P") * 8
        libc = c_library() if self.system == "Linux" else ("", "")
        mac_version = platform.mac_ver()[0] if self.system == "Darwin" else ""
        ok, words = platform_verdict(self.system, platform.machine(), bits, libc, mac_version)
        if not ok:
            return self.fail("System", words, unsupported_lines())
        say("System", "ok", words + (", inside Windows (WSL)" if self.wsl else ""))
        return 0

    def disk(self):
        places = [("the repository", self.root)]
        for label, arguments in (("uv's downloads", ("cache", "dir")), ("uv's Pythons", ("python", "dir"))):
            status, output = run_quiet(self.uv_command(*arguments), self.root, self.environ)
            if status == 0 and output.strip():
                places.append((label, output.strip().splitlines()[-1]))
        # One line per disk: the repository and uv's folders are on one disk on most computers.
        disks = []
        for label, path in places:
            found = existing(path)
            if found is None:
                continue
            device = os.stat(found).st_dev
            for disk in disks:
                if disk[0] == device:
                    disk[2].append(label)
                    break
            else:
                disks.append((device, found, [label]))
        words = []
        for _, path, labels in disks:
            try:
                free = shutil.disk_usage(path).free
            except OSError:
                continue
            if free < DISK_AT_LEAST:
                return self.fail("Disk", "{} free for {} ({}): the setup needs {}, and each pack about 103 "
                                 "MB a sweep".format(megabytes(free), " and ".join(labels), path,
                                                     megabytes(DISK_AT_LEAST)),
                                 setup_again("Free some space there, then run the setup again:"))
            words.append("{} for {}".format(megabytes(free), " and ".join(labels)))
        say("Disk", "ok", "free: " + "; ".join(words))
        return 0

    def folder(self):
        if self.wsl and self.root.startswith("/mnt/"):
            say("Folder", "warning", "on a Windows drive, which WSL reads slowly")
            advise([Words("Better: keep the repository in your Linux home folder (cd ~, then get it there).")])
            return 0
        service = cloud_folder(self.root)
        if service is None:
            say("Folder", "ok", "not in a folder a cloud service synchronises")
            return 0
        say("Folder", "warning", "in a folder {} synchronises: it would upload the 250 MB of libraries, and "
            "may lock their files while uv writes them".format(service))
        advise([Words("Better: keep the repository in a folder of your own that nothing synchronises.")])
        return 0

    def lock(self):
        # `--locked`: uv.lock must stay as it is; `--offline`: no network; this script's Python,
        # 3.10 or later, for uv to read the project with, so that none is downloaded for it.
        status, output = run_quiet(self.uv_command("lock", "--locked", "--offline", "--python", sys.executable),
                                   self.root, self.environ)
        if status != 0:
            show_tail(output, 6)
            _, words, lines = uv_failure_words(output, self.clone, self.uv_update, offline_check=True)
            return self.fail("Lock", words, lines)
        say("Lock", "ok", "pyproject.toml and uv.lock agree")
        return 0

    def is_installed(self):
        """Whether the project's environment holds every library already: uv's dry run, offline. A uv
        without `sync --dry-run` (before 0.5.x) answers no, and the network is checked."""
        status, output = run_quiet(self.uv_command("sync", "--locked", "--offline", "--dry-run",
                                                   "--python", TOOLS_PYTHON), self.root, self.environ)
        return status == 0 and "would make no changes" in output.lower()

    def network(self):
        if self.installed:
            say("Network", "ok", "not needed: every library is installed already")
            return 0
        answer = reachable(PACKAGE_INDEX, expect="numpy")
        if answer == "portal":
            return self.fail("Network", "this network answers with its own login page in place of pypi.org",
                             setup_again("Open a browser, log in to the network, then run the setup again:"))
        if not answer:
            # uv may still hold every download it needs from an earlier install: it tries offline.
            self.offline = True
            say("Network", "warning", "pypi.org, where the libraries come from, does not answer: the "
                "install tries with what uv downloaded before")
            return 0
        status, _ = run_quiet(self.uv_command("python", "find", TOOLS_PYTHON), self.root, self.environ)
        if status == 0:
            say("Network", "ok", "pypi.org answers; Python {} is on this computer already".format(TOOLS_PYTHON))
            return 0
        # The host from uv itself: releases.astral.sh for a recent uv, github.com for an older one.
        status, output = run_quiet(self.uv_command("python", "list", TOOLS_PYTHON, "--show-urls",
                                                   "--python-preference", "only-managed"),
                                   self.root, self.environ)
        match = re.search(r"https://([^/\s]+)/", output) if status == 0 else None
        host = match.group(1) if match else "github.com"
        if not reachable("https://{}/".format(host)):
            return self.fail("Network", "{}, where uv downloads Python {} from, does not answer".format(
                host, TOOLS_PYTHON), no_internet_lines())
        say("Network", "ok", "pypi.org answers, and {}, for Python {}".format(host, TOOLS_PYTHON))
        return 0

    def install(self):
        arguments = ["sync", "--locked"] + (["--offline"] if self.offline else []) + ["--python", TOOLS_PYTHON]
        say("Install", "...", "uv {}; uv's own lines:".format(" ".join(arguments)))
        status, output = run_shown(self.uv_command(*arguments), self.root, self.environ)
        if status != 0:
            kind, words, lines = uv_failure_words(output, self.clone, self.uv_update,
                                                  certificates=self.certificates_command())
            if self.offline and kind in ("network", "unsupported", "other"):
                # Offline, a library or a Python uv has not downloaded before reads as missing.
                return self.fail("Install", "this computer has no internet, and uv has not downloaded "
                                 "everything before", no_internet_lines())
            return self.fail("Install", words, lines)
        say("Install", "ok", "the libraries are installed")
        return 0

    def certificates_command(self):
        """The setup's command with uv trusting this computer's certificates, by the variable this uv
        reads, which its help names; "" when one of them is set already."""
        if any(os.environ.get(variable) for variable in CERTIFICATE_VARIABLES):
            return ""
        _, output = run_quiet(self.uv_command("sync", "--help"), self.root, self.environ)
        variable = CERTIFICATE_VARIABLES[0] if CERTIFICATE_VARIABLES[0] in output else CERTIFICATE_VARIABLES[1]
        return certificates_command(self.system, variable)

    def run_in_project(self, arguments):
        """`uv run` in the project's environment, offline as on the stand: (status, output)."""
        return run_quiet(self.uv_command("run", "--locked", "--offline", "--python", TOOLS_PYTHON)
                         + list(arguments), self.root, self.environ)

    def reinstall_lines(self):
        return [Words("Install the libraries again from the start:"),
                "uv sync --locked --reinstall --python " + TOOLS_PYTHON] + setup_again()

    def libraries(self, folder):
        with open(os.path.join(self.root, "pyproject.toml"), encoding="utf-8") as file:
            modules = dependency_modules(file.read())
        # A file of its own, as Windows' command line carries a program of several lines badly.
        script = os.path.join(folder, "check_libraries.py")
        with open(script, "w", encoding="utf-8") as file:
            file.write("MODULES = {!r}\n".format(modules) + LIBRARIES_CHECK)
        status, output = self.run_in_project(["python", "-B", script])
        result = None
        for line in output.splitlines():
            if line.startswith("SETUP_RESULT "):
                result = json.loads(line[len("SETUP_RESULT "):])
        if status != 0 or result is None:
            show_tail(output, 10)
            return self.fail("Libraries", "the installed libraries do not start", self.reinstall_lines())
        if result["failed"]:
            return self.fail("Libraries", "not importable: " + ", ".join(
                "{} ({})".format(name, why) for name, why in result["failed"].items()), self.reinstall_lines())
        say("Libraries", "ok", ", ".join("{} {}".format(name, version)
                                         for name, version in result["versions"].items()))
        cache = matplotlib_cache_words(output, self.system, existing)
        if cache is not None:
            say("matplotlib", "warning", cache[0])
            advise(cache[1])
        sone = result["sone"]
        if not loudness_verdict(sone):
            got = result["mosqito"] or "{} sone".format(sone)
            return self.fail("MOSQITO", "a 1 kHz tone at 40 dB SPL gives {}, not 1 sone within 2 %".format(got),
                             self.reinstall_lines())
        say("MOSQITO", "ok", "a 1 kHz tone at 40 dB SPL is {:.3f} sone, as it must be (1 within 2 %)".format(sone))
        return 0

    def proof(self, folder):
        free = shutil.disk_usage(folder).free
        if free < PROOF_DISK_AT_LEAST:
            return self.fail("Proof", "{} free in the temporary folder {}: the proof needs {}".format(
                megabytes(free), folder, megabytes(PROOF_DISK_AT_LEAST)),
                setup_again("Free some space there, then run the setup again:"))
        pack = os.path.join(folder, "pack.zip")
        out = os.path.join(folder, "analysis")
        started = time.monotonic()
        status, output = self.run_in_project(["python", "-B", os.path.join("tools", "fake_experiment.py"),
                                              os.path.join(folder, "fake"),
                                              "--with-base", "--tones", "--pack", pack])
        if status != 0 or not os.path.isfile(pack):
            show_tail(output, 10)
            return self.proof_failed(folder, "the fake experiment was not written")
        written = time.monotonic()
        status, output = self.run_in_project(["python", "-B", os.path.join("tools", "analyze.py"), pack, "--out", out])
        analysed = time.monotonic()
        report = os.path.join(out, "report.md")
        html = os.path.join(out, "report.html")
        charts = os.path.join(out, "charts")
        count = len(os.listdir(charts)) if os.path.isdir(charts) else 0
        if status != 0 or not os.path.isfile(report) or count == 0:
            show_tail(output, 10)
            return self.proof_failed(folder, "the analyzer ended with exit status {}, not 0".format(status))
        reports = "report.html, report.md" if os.path.isfile(html) else "report.md"
        say("Proof", "ok", "a fake experiment and its base written in {:.1f} s, analysed offline in "
            "{:.1f} s: {} and {} charts".format(written - started, analysed - written, reports, count))
        if self.options.keep:
            say("Kept", "note", "the proof's folder, {}; its report opens with:".format(folder))
            advise([open_command(self.system, self.wsl, html if os.path.isfile(html) else report)])
        return 0

    def proof_failed(self, folder, words):
        self.options.keep = True  # left for whoever looks into it
        return self.fail("Proof", "{}; its folder is kept: {}".format(words, folder),
                         setup_again("Run the setup again; if it stops the same way, show these lines to "
                                     "whoever looks after the stand:"))

    def next_commands(self, command=ANALYZE_COMMAND):
        """The command to run next, after the line that makes this terminal find uv when it does
        not yet, and a `cd` to the repository when the terminal is elsewhere."""
        lines = [self.uv_not_on_path] if self.uv_not_on_path else []
        if os.path.normcase(os.path.abspath(os.getcwd())) != os.path.normcase(self.root):
            lines.append('cd "{}"'.format(self.root))
        return lines + [command]


def print_in_utf8():
    """Standard output and error in UTF-8 whatever the system's code page, as the analyzer prints:
    a path holding a letter the code page lacks must not stop the setup. Python 3.7 and later."""
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")


def main(arguments=None):
    print_in_utf8()
    parser = argparse.ArgumentParser(
        description="Check this computer, install the analyzer's libraries with uv, and prove they work.",
        epilog="Exit status: 0 ready (with --check-only, every check passed); 1 something to fix, "
               "which the last lines say; 2 a command-line mistake.")
    parser.add_argument("--check-only", action="store_true",
                        help="the checks alone: install nothing, prove nothing, use no network")
    parser.add_argument("--keep", action="store_true",
                        help="keep the proof's folder, and say how to open its report")
    options = parser.parse_args(arguments)

    # Step 1, before anything an older Python lacks.
    if not check_python(sys.version_info, platform.system(), os.path.expanduser("~"), os.environ,
                        shutil.which, os.path.isfile):
        return 1
    say("Python", "ok", "{} runs this script".format(platform.python_version()))

    setup = Setup(options)
    for step in (setup.repository, setup.find_uv, setup.git, setup.system_check, setup.disk,
                 setup.folder, setup.lock):
        if step() != 0:
            return 1
    setup.installed = setup.is_installed()
    if options.check_only:
        if setup.installed:
            say("Install", "ok", "every library is installed already")
            print("Checks passed, and the libraries are installed. Analyse a pack:")
            advise(setup.next_commands())
        else:
            say("Install", "note", "not yet: --check-only installs nothing")
            print("Checks passed. Install the libraries and prove them:")
            advise(setup.next_commands(SETUP_COMMAND))
        return 0
    for step in (setup.network, setup.install):
        if step() != 0:
            return 1
    folder = tempfile.mkdtemp(prefix="propeller_prober_setup_")
    try:
        for step in (setup.libraries, setup.proof):
            if step(folder) != 0:
                return 1
    finally:
        if not options.keep:
            shutil.rmtree(folder, ignore_errors=True)
    if setup.uv_not_on_path:
        print("Ready, once this terminal finds uv (the first line below) or in a new one. Then analyse a pack:")
    else:
        print("Ready. Analyse a pack:")
    advise(setup.next_commands())
    return 0


if __name__ == "__main__":
    sys.exit(main())
