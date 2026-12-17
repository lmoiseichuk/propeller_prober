#!/usr/bin/env python3
# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
"""The pages' ES modules as one classic script: each module in its own function scope, its
imports read from the modules before it, its exports returned. Enough for lines.js, connection.js,
charts.js, report.js and the views, which import only by name or as a namespace. MODULES is in the
order they depend on one another: a module comes after every module it imports."""
import re
from pathlib import Path

MODULES = [("lines", "js/lines.js"), ("connection", "js/connection.js"), ("pictures", "js/pictures.js"),
           ("charts", "js/charts.js"), ("report", "js/report.js"),
           ("setup", "js/views/setup.js"), ("experiments", "js/views/experiments.js"), ("run", "js/views/run.js"),
           ("results", "js/views/results.js"), ("home", "js/views/home.js"), ("settings", "js/views/settings.js")]


def variable_for(source):
    name = Path(source).stem
    return f"module_{name}"


def transform(text, replace_connection=None):
    """`export` taken off, each import made a const from the module it names."""
    exports = re.findall(r"^export (?:async )?(?:function|const|let|class) ([A-Za-z_$][\w$]*)", text, re.M)
    text = re.sub(r"^export ", "", text, flags=re.M)

    def named(match):
        return f"const {{{match.group(1)}}} = {variable_for(match.group(2))};"

    def namespace(match):
        target = variable_for(match.group(2))
        if replace_connection is not None and target == "module_connection":
            target = replace_connection
        return f"const {match.group(1)} = {target};"

    text = re.sub(r"^import \{([^}]*)\} from \"([^\"]+)\";", named, text, flags=re.M | re.S)
    text = re.sub(r"^import \* as (\w+) from \"([^\"]+)\";", namespace, text, flags=re.M)
    return text, exports


def bundle(pages, replace_connection=None):
    parts = []
    for name, path in MODULES:
        # The pages are UTF-8, as index.html's `<meta charset>` says: read so whatever the
        # system's own encoding.
        text, exports = transform((Path(pages) / path).read_text(encoding="utf-8"), replace_connection)
        parts.append(f"const module_{name} = (() => {{\n{text}\nreturn {{ {', '.join(exports)} }};\n}})();")
    return "\n".join(parts)


def tests_script(pages):
    text = (Path(pages) / "tests.html").read_text(encoding="utf-8")
    body = re.search(r'<script type="module">(.*?)</script>', text, re.S).group(1)
    script, _ = transform(body)
    return script
