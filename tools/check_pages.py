#!/usr/bin/env python3
# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
"""Static checks of the pages' JavaScript, for a host with no JavaScript engine.

    python3 -B tools/check_pages.py firmware/pages

Tokenizes each module and each inline script (strings, template literals, regular expressions,
comments), then reports: unbalanced brackets; names imported but not exported; identifiers used but
declared nowhere in the file and not a browser global; ids asked with getElementById that are not
in index.html; duplicate ids; non-ASCII characters in JavaScript; an /assets/ address in the pages
that names no file the board serves, and the docs' pictures listed differently by build.rs and
tools/pages.py; a field of the setup page's help with no input in its view, or the other way about.
A rough check, not a parser: it treats every declaration as file-wide, so it misses
scope errors, and may report a false alarm.
"""
import re
import sys
from pathlib import Path

PUNCTUATORS = sorted([
    "===", "!==", "**=", "...", "<<=", ">>=", ">>>", "&&=", "||=", "??=",
    "=>", "==", "!=", "<=", ">=", "&&", "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=",
    "&=", "|=", "^=", "**", "<<", ">>",
    "{", "}", "(", ")", "[", "]", ";", ",", "<", ">", "+", "-", "*", "%", "&", "|", "^", "!", "~",
    "?", ":", "=", ".", "/",
], key=len, reverse=True)

KEYWORDS = {
    "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
    "else", "export", "extends", "finally", "for", "function", "if", "import", "in", "instanceof",
    "new", "return", "super", "switch", "this", "throw", "try", "typeof", "var", "void", "while",
    "with", "yield", "let", "static", "await", "async", "of", "from", "as", "null", "true", "false",
    "undefined", "get", "set",
}

GLOBALS = {
    "window", "document", "location", "history", "console", "performance", "setTimeout",
    "clearTimeout", "setInterval", "clearInterval", "Promise", "Map", "Set", "Math", "Number",
    "String", "Object", "JSON", "Date", "Error", "URL", "URLSearchParams", "WebSocket",
    "encodeURIComponent", "decodeURIComponent", "Infinity", "NaN", "Array", "navigator", "globalThis",
    "arguments", "Boolean", "RegExp", "TypeError", "fetch", "AbortController",
}

# After these a `/` starts a regular expression; after anything else it divides.
REGEX_AFTER = {
    "(", ",", "=", ":", "[", "!", "&", "|", "?", "{", "}", ";", "+", "-", "*", "%", "<", ">", "~",
    "^", "&&", "||", "??", "==", "===", "!=", "!==", "=>", "return", "typeof", "case", "in", "of",
    "new", "delete", "void", "throw", "else", "do", "+=", "-=",
}


class Token:
    def __init__(self, kind, text, line):
        self.kind = kind  # name, number, string, template, regex, punctuator
        self.text = text
        self.line = line

    def __repr__(self):
        return f"{self.kind}:{self.text!r}@{self.line}"


def tokenize(source, problems, where):
    tokens = []
    i = 0
    line = 1
    n = len(source)
    # Each entry: the depth of braces inside a template's ${ } expression.
    template_depths = []

    def last_text():
        return tokens[-1].text if tokens else None

    def read_template_part(start):
        """From just after a ` or a closing } of ${ }: to the next ${ or the closing `."""
        nonlocal line
        j = start
        while j < n:
            c = source[j]
            if c == "\\":
                j += 2
                continue
            if c == "\n":
                line += 1
            if c == "`":
                return j + 1, False
            if source.startswith("${", j):
                return j + 2, True
            j += 1
        problems.append(f"{where}:{line}: a template literal never ends")
        return n, False

    while i < n:
        c = source[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c in " \t\r":
            i += 1
            continue
        if source.startswith("//", i):
            end = source.find("\n", i)
            i = n if end < 0 else end
            continue
        if source.startswith("/*", i):
            end = source.find("*/", i + 2)
            if end < 0:
                problems.append(f"{where}:{line}: a comment never ends")
                return tokens
            line += source.count("\n", i, end)
            i = end + 2
            continue
        if c in "\"'":
            j = i + 1
            while j < n and source[j] != c:
                if source[j] == "\\":
                    j += 1
                elif source[j] == "\n":
                    problems.append(f"{where}:{line}: a string runs past its line")
                    break
                j += 1
            tokens.append(Token("string", source[i:j + 1], line))
            i = j + 1
            continue
        if c == "`":
            start_line = line
            i, opened = read_template_part(i + 1)
            tokens.append(Token("template", "`", start_line))
            if opened:
                template_depths.append(0)
                tokens.append(Token("punctuator", "${", line))
            continue
        if c == "}" and template_depths and template_depths[-1] == 0:
            template_depths.pop()
            tokens.append(Token("punctuator", "}$", line))
            i, opened = read_template_part(i + 1)
            if opened:
                template_depths.append(0)
                tokens.append(Token("punctuator", "${", line))
            continue
        if c == "/" and (last_text() is None or last_text() in REGEX_AFTER):
            j = i + 1
            in_class = False
            while j < n:
                d = source[j]
                if d == "\\":
                    j += 2
                    continue
                if d == "\n":
                    problems.append(f"{where}:{line}: a regular expression runs past its line")
                    break
                if d == "[":
                    in_class = True
                elif d == "]":
                    in_class = False
                elif d == "/" and not in_class:
                    break
                j += 1
            j += 1
            while j < n and source[j].isalpha():
                j += 1
            tokens.append(Token("regex", source[i:j], line))
            i = j
            continue
        match = re.match(r"[A-Za-z_$][A-Za-z0-9_$]*", source[i:])
        if match:
            tokens.append(Token("name", match.group(0), line))
            i += len(match.group(0))
            continue
        match = re.match(r"[0-9][0-9_]*(\.[0-9]+)?([eE][-+]?[0-9]+)?|\.[0-9]+", source[i:])
        if match:
            tokens.append(Token("number", match.group(0), line))
            i += len(match.group(0))
            continue
        for punctuator in PUNCTUATORS:
            if source.startswith(punctuator, i):
                if template_depths:
                    if punctuator == "{":
                        template_depths[-1] += 1
                    elif punctuator == "}":
                        template_depths[-1] -= 1
                tokens.append(Token("punctuator", punctuator, line))
                i += len(punctuator)
                break
        else:
            problems.append(f"{where}:{line}: an unexpected character {c!r}")
            i += 1
    if template_depths:
        problems.append(f"{where}: a template's ${{ }} never closes")
    return tokens


def check_brackets(tokens, problems, where):
    pairs = {")": "(", "]": "[", "}": "{", "}$": "${"}
    stack = []
    for token in tokens:
        if token.kind != "punctuator":
            continue
        if token.text in ("(", "[", "{", "${"):
            stack.append(token)
        elif token.text in pairs:
            if not stack or stack[-1].text != pairs[token.text]:
                opened = stack[-1] if stack else None
                problems.append(f"{where}:{token.line}: {token.text} closes {opened}")
                return
            stack.pop()
    for token in stack:
        problems.append(f"{where}:{token.line}: {token.text} never closed")


def matching(tokens, index):
    """The index of the bracket that closes the one at `index`."""
    opener = tokens[index].text
    closer = {"(": ")", "[": "]", "{": "}"}[opener]
    depth = 0
    for j in range(index, len(tokens)):
        text = tokens[j].text
        if tokens[j].kind == "punctuator" and text == opener:
            depth += 1
        elif tokens[j].kind == "punctuator" and text == closer:
            depth -= 1
            if depth == 0:
                return j
    return len(tokens) - 1


def names_in_pattern(tokens, start, end):
    """Identifiers bound by a parameter list or a destructuring pattern between two indexes:
    a name followed by `,`, `)`, `]`, `}` or `=` at any depth, not a property key."""
    bound = set()
    for j in range(start, end):
        token = tokens[j]
        if token.kind != "name" or token.text in KEYWORDS:
            continue
        following = tokens[j + 1].text if j + 1 < len(tokens) else ""
        previous = tokens[j - 1].text if j > 0 else ""
        if previous == ".":
            continue
        if following in (",", ")", "]", "}", "=", "...") or previous == "...":
            bound.add(token.text)
        if following == ":" and previous in ("{", ","):
            continue
    return bound


def analyse_names(tokens, problems, where):
    declared = set()
    used = {}
    exported = set()
    imports = []
    count = len(tokens)
    for index, token in enumerate(tokens):
        text = token.text
        previous = tokens[index - 1].text if index > 0 else ""
        following = tokens[index + 1].text if index + 1 < count else ""
        if token.kind != "name":
            continue
        if text in ("function", "class") and following not in ("(",):
            name = tokens[index + 1]
            if name.kind == "name":
                declared.add(name.text)
                if previous == "export" or (previous == "async" and index > 1 and tokens[index - 2].text == "export"):
                    exported.add(name.text)
        if text in ("const", "let", "var"):
            name = tokens[index + 1]
            if name.kind == "name":
                declared.add(name.text)
                if previous == "export":
                    exported.add(name.text)
            elif name.text in ("[", "{"):
                declared |= names_in_pattern(tokens, index + 2, matching(tokens, index + 1) + 1)
        if text == "import" and following == "{":
            close = matching(tokens, index + 1)
            names = []
            j = index + 2
            while j < close:
                if tokens[j].kind == "name":
                    if j + 2 < close and tokens[j + 1].text == "as":
                        names.append(tokens[j].text)
                        declared.add(tokens[j + 2].text)
                        j += 3
                        continue
                    names.append(tokens[j].text)
                    declared.add(tokens[j].text)
                j += 1
            source = tokens[close + 2].text.strip("\"'") if close + 2 < count else ""
            imports.append((names, source, token.line))
        if text == "import" and following == "*":
            declared.add(tokens[index + 3].text)
            source = tokens[index + 5].text.strip("\"'")
            imports.append((["*"], source, token.line))
        if text == "catch" and following == "(":
            declared.add(tokens[index + 2].text)
        # Parameters: function f(a, b), a method m(a) {, an arrow (a, b) => or a =>.
        if following == "=>" and previous != ".":
            declared.add(text)
    for index, token in enumerate(tokens):
        if token.kind == "punctuator" and token.text == "(":
            close = matching(tokens, index)
            after = tokens[close + 1].text if close + 1 < count else ""
            before = tokens[index - 1] if index > 0 else None
            is_function = before is not None and (
                (before.kind == "name" and index > 1 and tokens[index - 2].text == "function")
                or before.text == "function"
            )
            is_method = before is not None and before.kind == "name" and after == "{" and before.text not in (
                "if", "for", "while", "switch", "catch", "with")
            if after == "=>" or is_function or is_method:
                declared |= names_in_pattern(tokens, index + 1, close + 1)
    for index, token in enumerate(tokens):
        if token.kind != "name" or token.text in KEYWORDS or token.text in GLOBALS:
            continue
        previous = tokens[index - 1].text if index > 0 else ""
        following = tokens[index + 1].text if index + 1 < count else ""
        if previous in (".", "?."):
            continue
        if following == ":" and previous in ("{", ","):
            continue  # an object's key
        # A method's definition: name ( ... ) {
        if following == "(" and tokens[matching(tokens, index + 1) + 1].text == "{" and previous in ("{", "}", ";", "async", "static"):
            continue
        used.setdefault(token.text, token.line)
    for name, line in sorted(used.items(), key=lambda item: item[1]):
        if name not in declared:
            problems.append(f"{where}:{line}: `{name}` is used and declared nowhere in the file")
    return exported, imports


def check_await_and_duplicates(tokens, problems, where):
    """Two SyntaxErrors that kill a module and every module importing it: `await` in a function
    that is not `async`, and one name declared twice at the module's top level."""
    count = len(tokens)
    # Each function's body: (first token, last token, whether async).
    bodies = []
    for index, token in enumerate(tokens):
        if token.kind == "name" and token.text == "function":
            j = index + 1
            while j < count and tokens[j].text != "(":
                j += 1
            close = matching(tokens, j)
            if close + 1 < count and tokens[close + 1].text == "{":
                is_async = index > 0 and tokens[index - 1].text == "async"
                bodies.append((close + 1, matching(tokens, close + 1), is_async))
        if token.kind == "punctuator" and token.text == "=>":
            # The arrow's parameters: one name, or ( ... ) before it.
            before = index - 1
            if tokens[before].text == ")":
                depth = 0
                j = before
                while j >= 0:
                    if tokens[j].text == ")":
                        depth += 1
                    elif tokens[j].text == "(":
                        depth -= 1
                        if depth == 0:
                            break
                    j -= 1
                start = j
            else:
                start = before
            is_async = start > 0 and tokens[start - 1].text == "async"
            if index + 1 < count and tokens[index + 1].text == "{":
                bodies.append((index + 1, matching(tokens, index + 1), is_async))
            else:
                # An expression body: up to the next , ) ; or } at its own depth.
                depth = 0
                j = index + 1
                while j < count:
                    text = tokens[j].text
                    if text in ("(", "[", "{", "${"):
                        depth += 1
                    elif text in (")", "]", "}", "}$"):
                        if depth == 0:
                            break
                        depth -= 1
                    elif text in (",", ";") and depth == 0:
                        break
                    j += 1
                bodies.append((index + 1, j, is_async))
        # A method: name ( ... ) { inside a class.
        if (token.kind == "name" and index + 1 < count and tokens[index + 1].text == "("
                and index > 0 and tokens[index - 1].text in ("{", "}", ";", "async")):
            close = matching(tokens, index + 1)
            if close + 1 < count and tokens[close + 1].text == "{" and token.text not in ("if", "for", "while", "switch", "catch", "function"):
                is_async = tokens[index - 1].text == "async"
                bodies.append((close + 1, matching(tokens, close + 1), is_async))
    for index, token in enumerate(tokens):
        if token.kind == "name" and token.text == "await":
            inside = [body for body in bodies if body[0] < index < body[1]]
            if not inside:
                continue  # top-level await in a module: allowed
            innermost = max(inside, key=lambda body: body[0])
            if not innermost[2]:
                problems.append(f"{where}:{token.line}: `await` in a function that is not async")
    # Top-level declarations: at brace depth 0.
    depth = 0
    seen = {}
    for index, token in enumerate(tokens):
        if token.kind == "punctuator" and token.text in ("{", "${"):
            depth += 1
        elif token.kind == "punctuator" and token.text in ("}", "}$"):
            depth -= 1
        elif depth == 0 and token.kind == "name" and token.text in ("const", "let", "var", "function", "class"):
            name = tokens[index + 1]
            if name.kind == "name":
                if name.text in seen:
                    problems.append(f"{where}:{name.line}: `{name.text}` declared twice at the top level (first at line {seen[name.text]})")
                seen[name.text] = name.line


def scripts_of_html(text):
    """Each inline script's text and whether it is a module, with the line it starts on."""
    found = []
    for match in re.finditer(r"<script([^>]*)>(.*?)</script>", text, re.S):
        attributes, body = match.group(1), match.group(2)
        if "src=" in attributes:
            continue
        line = text.count("\n", 0, match.start(2)) + 1
        found.append((body, 'type="module"' in attributes, line))
    return found


def check_assets(root, problems):
    """Every /assets/<path> the pages name is a file the board serves: one under the pages folder,
    or a picture of doc/ that build.rs's DOC_PICTURES puts beside them -- which tools/pages.py's
    DOC_PICTURES must list alike, so that the pages on this computer show what the board shows.
    build.rs, pages.py and doc/ are found from this tool's own place, whatever pages folder it was
    given: a copy of the folder is checked against this repository's lists."""
    repository = Path(__file__).resolve().parent.parent
    try:
        build = (repository / "firmware" / "build.rs").read_text()
        tool = (repository / "tools" / "pages.py").read_text()
    except OSError as error:
        problems.append(f"the docs' pictures not checked: {error}")
        return
    found = re.search(r"const DOC_PICTURES: \[&str; \d+\] = \[([^\]]*)\];", build)
    if not found:
        problems.append("build.rs: no DOC_PICTURES list")
        return
    pictures = re.findall(r'"([^"]+)"', found.group(1))
    tool_found = re.search(r"^DOC_PICTURES = \(([^)]*)\)", tool, re.M)
    tool_pictures = re.findall(r'"([^"]+)"', tool_found.group(1)) if tool_found else None
    if tool_pictures != pictures:
        problems.append(f"tools/pages.py's DOC_PICTURES {tool_pictures} differ from build.rs's {pictures}")
    for name in pictures:
        if not (repository / "doc" / name).is_file():
            problems.append(f"build.rs: DOC_PICTURES names doc/{name}, which is not there")
    for page in sorted(root.glob("*.html")):
        for match in re.finditer(r'(?:src|href)="/assets/([^"?#]+)"', page.read_text()):
            path = match.group(1)
            if path in pictures:
                continue
            if not (root / path).is_file():
                problems.append(f"{page.name}: /assets/{path} names no file the board serves")


def check_setup_fields(root, problems):
    """**Every field the setup page helps with has its input there**, and every input its help:
    each key of setup.js's FIELD_HELP a `data-field` in index.html's setup view, and each
    `data-field` there a key. The view builds a field's row from that markup alone, which the
    pages' tests, with no page to read, never see: a tick box such as `dry_run`'s or
    `top_turn_zero`'s could go from index.html with every one of them passing."""
    try:
        setup = (root / "js" / "views" / "setup.js").read_text()
        index = (root / "index.html").read_text()
    except OSError as error:
        problems.append(f"the setup page's fields not checked: {error}")
        return
    help_found = re.search(r"^const FIELD_HELP = \{\n(.*?)^\};", setup, re.M | re.S)
    view_found = re.search(r'<section id="view-setup".*?</section>', index, re.S)
    if not help_found or not view_found:
        problems.append("the setup page's fields not checked: setup.js's FIELD_HELP or index.html's setup view not found")
        return
    helped = re.findall(r"^  ([a-z_0-9]+): ", help_found.group(1), re.M)
    inputs = re.findall(r'<(?:input|select|textarea)\b[^>]*\sdata-field="([^"]+)"', view_found.group(0))
    for field in helped:
        if field not in inputs:
            problems.append(f"setup.js: FIELD_HELP has {field}, which index.html's setup view has no input for")
    for field in inputs:
        if field not in helped:
            problems.append(f"index.html: the setup view's input {field} has no help in setup.js's FIELD_HELP")


def main():
    root = Path(sys.argv[1])
    problems = []
    exports = {}
    all_imports = []
    ids_asked = []
    sources = {}
    for path in sorted(root.rglob("*.js")):
        text = path.read_text()
        sources[path] = text
        for number, row in enumerate(text.split("\n"), 1):
            if any(ord(character) > 127 for character in row):
                problems.append(f"{path.relative_to(root)}:{number}: a character outside ASCII")
        where = str(path.relative_to(root))
        tokens = tokenize(text, problems, where)
        check_brackets(tokens, problems, where)
        check_await_and_duplicates(tokens, problems, where)
        exported, imports = analyse_names(tokens, problems, where)
        exports[path.resolve()] = exported
        for names, source, line in imports:
            all_imports.append((path, names, source, line))
        # Asked directly, or through a view's own `element(id)`.
        for match in re.finditer(r'(?:getElementById|\belement)\("([^"]+)"\)', text):
            ids_asked.append((where, match.group(1)))
    for path in sorted(root.glob("*.html")):
        text = path.read_text()
        for body, is_module, start in scripts_of_html(text):
            where = f"{path.name}(script at line {start})"
            tokens = tokenize(body, problems, where)
            check_brackets(tokens, problems, where)
            check_await_and_duplicates(tokens, problems, where)
            if is_module:
                _, imports = analyse_names(tokens, problems, where)
                for names, source, line in imports:
                    all_imports.append((path, names, source, line))
            else:
                analyse_names(tokens, problems, where)
            for match in re.finditer(r'getElementById\("([^"]+)"\)', body):
                ids_asked.append((where, match.group(1)))
    for path, names, source, line in all_imports:
        target = (path.parent / source).resolve()
        if target not in exports:
            problems.append(f"{path.name}:{line}: imports {source}, which is not there")
            continue
        for name in names:
            if name != "*" and name not in exports[target]:
                problems.append(f"{path.name}:{line}: imports {name} from {source}, which does not export it")
    index = (root / "index.html").read_text()
    ids = re.findall(r'\sid="([^"]+)"', index)
    for duplicate in sorted({identifier for identifier in ids if ids.count(identifier) > 1}):
        problems.append(f"index.html: the id {duplicate} is given twice")
    tests_ids = re.findall(r'\sid="([^"]+)"', (root / "tests.html").read_text())
    for where, identifier in ids_asked:
        known = tests_ids if where.startswith("tests.html") else ids
        if identifier not in known:
            problems.append(f"{where}: asks for the id {identifier}, which the page does not have")
    # The view modules shell.js names, and the exports each must have.
    shell = sources[root / "js" / "shell.js"]
    for module in re.findall(r'module: "\./(views/[a-z_]+\.js)"', shell):
        target = (root / "js" / module).resolve()
        if target not in exports:
            problems.append(f"shell.js names {module}, which is not there")
            continue
        for needed in ("enter", "leave"):
            if needed not in exports[target]:
                problems.append(f"{module} does not export {needed}")
    check_assets(root, problems)
    check_setup_fields(root, problems)
    for problem in problems:
        print(problem)
    print(f"{len(problems)} problems")


if __name__ == "__main__":
    main()
