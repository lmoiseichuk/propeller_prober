# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**report.html: the report for a browser, made from report.md** (doc/analysis.md, "The analyzer").

A student's computer opens a .md file as plain text, and each chart alone in an image viewer; a
browser opens an .html file, offline, with a double-click. So beside report.md the analyzer writes
report.html, made from report.md's text alone: the same words, tables and charts, in the same
order, the charts the very files in charts/ that report.md links. Nothing of the page comes from
anywhere else, so the two cannot disagree; it holds no script and loads nothing from the network.

The renderer reads exactly the Markdown the analyzer writes, CommonMark with GitHub's pipe tables,
and no more:

- **headings** `#` to `######`, each with the anchor GitHub gives it: the analyzer's own rule for a
  heading of plain text (analyze.py's `heading_anchor`, passed in), a repeated one numbered `-1`,
  `-2` and on, as GitHub numbers it, so that the experiments table's links reach their sections;
- **paragraphs**, **block quotes** (the banners), **lists** of `-` or `*` items, and the **rule**
  `---` above the footer;
- **pipe tables**, each column aligned as its line of dashes says, a `\\|` in a cell its `|`;
- **<details>** and **<summary>**, the only HTML report.md holds, each on a line of its own, the
  summary's text read as HTML's and written again, escaped;
- inside a block: **code spans** (every text from an input is one, shown literally), **bold** and
  *italic*, **links** to an anchor of the page, **images** of charts/, each a link to its chart at
  full size, and a backslash before ASCII punctuation, which stands for the character itself.

A chart on a line of its own, as report.md gives every chart, carries its width and height, read
from its own file by the caller ([`render`]'s `chart_size`), so that a browser keeps its place on
the page before it loads it.

Every text goes through html.escape, so that nothing an input holds is ever read as HTML. A link
or an image leading anywhere but to an anchor of the page or a file in charts/ is left as its text:
report.md holds none. The page's style, inline, follows the system's light or dark scheme; the
charts keep their own opaque light background in both.
"""
import html
import re
import string

#: **A heading**: one to six `#`, a space, its text.
HEADING = re.compile(r"(#{1,6}) (.*)")
#: **A table's second line**, its columns' alignments: `|---|---:|`, a colon at the right end of a
#: column's dashes aligning it to the right, at both ends to the centre.
ALIGNMENTS = re.compile(r"\|(?: *:?-+:? *\|)+")
#: **A list's item**: its mark, `-` or `*`, then a space and the item, or the mark alone for an
#: empty one.
LIST_ITEM = re.compile(r"([-*])(?: (.*))?")
#: **A line that is a chart alone**: `![description](charts/<name>)`.
IMAGE_LINE = re.compile(r"!\[(.*)\]\(([^()\s]+)\)")
#: **A <summary> line**, its text HTML already, as the analyzer escapes it.
SUMMARY = re.compile(r"<summary>(.*)</summary>")
#: **Where a link or an image may lead**: an anchor of the page, or a chart in charts/. Anything
#: else is shown as its text, never followed.
LINK_TARGET = re.compile(r"#[A-Za-z0-9_-]*|charts/[A-Za-z0-9_.-]+")
#: **A cell's `|`**, the ones no backslash escapes, where a row splits into its cells, as GitHub
#: splits one.
CELL_EDGE = re.compile(r"(?<!\\)\|")

#: **The page's style**: the system's sans-serif; the colours as tokens, light by default and dark
#: where the system asks for it, unless the page is marked light, or always when marked dark; wide
#: tables scrolled within their own box, so that the page never scrolls sideways at a phone's width.
#: A code span's text a little smaller than the text around it, its weight that text's, as an
#: experiment's id is in its heading; broken inside a word only where a line has no room for it
#: (`break-word`, which leaves a table's columns their ids' widths, where `anywhere` would break
#: every id of a narrow table mid-word).
STYLE = """
:root { color-scheme: light; --page: #f9f9f7; --surface: #fcfcfb; --ink: #0b0b0b; --ink-secondary: #52514e;
  --muted: #898781; --line: #e1e0d9; --code: #efeee9; --link: #2a78d6; --banner: #fdf1d6; --banner-edge: #eda100; }
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) { color-scheme: dark; --page: #0d0d0d; --surface: #1a1a19; --ink: #f0efec;
    --ink-secondary: #c3c2b7; --muted: #898781; --line: #2c2c2a; --code: #262624; --link: #7fb0ec;
    --banner: #2e2610; --banner-edge: #eda100; } }
:root[data-theme="dark"] { color-scheme: dark; --page: #0d0d0d; --surface: #1a1a19; --ink: #f0efec;
  --ink-secondary: #c3c2b7; --muted: #898781; --line: #2c2c2a; --code: #262624; --link: #7fb0ec;
  --banner: #2e2610; --banner-edge: #eda100; }
* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; text-size-adjust: 100%; }
body { margin: 0; background: var(--page); color: var(--ink);
  font: 15px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 1100px; margin: 0 auto; padding: 24px 16px 64px; }
h1 { font-size: 26px; margin: 0 0 8px; } h2 { font-size: 20px; margin: 0 0 8px; overflow-wrap: anywhere; }
h3 { font-size: 16px; margin: 24px 0 8px; } h4, h5, h6 { font-size: 15px; margin: 16px 0 8px; }
section { background: var(--surface); border: 1px solid var(--line); border-radius: 8px; padding: 16px;
  margin: 20px 0; }
nav { font-size: 14px; } nav ul { margin: 4px 0; padding-left: 20px; }
a { color: var(--link); }
p, li { overflow-wrap: anywhere; }
code { font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace; font-size: 0.87em;
  background: var(--code); border-radius: 3px; padding: 0 3px; white-space: pre-wrap; overflow-wrap: break-word; }
blockquote { margin: 12px 0; padding: 8px 12px; background: var(--banner); border-left: 4px solid var(--banner-edge);
  border-radius: 4px; }
blockquote p { margin: 4px 0; }
.table { overflow-x: auto; margin: 12px 0; }
table { border-collapse: collapse; font-size: 13px; }
th, td { padding: 4px 8px; border-bottom: 1px solid var(--line); vertical-align: top; text-align: left; }
th { color: var(--ink-secondary); font-weight: 600; }
th.right, td.right { text-align: right; font-variant-numeric: tabular-nums; }
th.centre, td.centre { text-align: center; }
details { margin: 12px 0; } summary { cursor: pointer; color: var(--ink-secondary); font-weight: 600; }
p.chart { margin: 8px 0 20px; }
p.chart img { display: block; max-width: 100%; height: auto; border: 1px solid var(--line); border-radius: 4px; }
hr { border: none; border-top: 1px solid var(--line); margin: 32px 0 16px; }
main > p:last-child { color: var(--ink-secondary); font-size: 13px; }
"""


def escape(text):
    """**Text as HTML shows it literally**: `&`, `<`, `>` and both quotes as entities."""
    return html.escape(text, quote=True)


def code_span_text(content):
    """**What a code span shows** (CommonMark): its text between the fences, a space taken off either
    end when both ends have one and it is not spaces alone."""
    if content.startswith(" ") and content.endswith(" ") and content.strip(" ") != "":
        return content[1:-1]
    return content


def closing_fence(text, start, length):
    """**Where a code span's closing fence begins**: the first run of backticks after `start` exactly
    `length` long, as a longer or a shorter run does not close it; None when none does."""
    position = start
    while True:
        found = text.find("`", position)
        if found < 0:
            return None
        end = found
        while end < len(text) and text[end] == "`":
            end += 1
        if end - found == length:
            return found
        position = end


def closing_bracket(text, start):
    """**Where the `]` that closes a link's or an image's text lies**, from just after its `[`:
    brackets inside counted in pairs, a code span and a backslash's character passed over; None
    when none closes it."""
    depth = 0
    position = start
    while position < len(text):
        character = text[position]
        if character == "\\" and position + 1 < len(text):
            position += 2
            continue
        if character == "`":
            run = len(text[position:]) - len(text[position:].lstrip("`"))
            closing = closing_fence(text, position + run, run)
            position = position + run if closing is None else closing + run
            continue
        if character == "[":
            depth += 1
        elif character == "]":
            if depth == 0:
                return position
            depth -= 1
        position += 1
    return None


def closing_emphasis(text, start, mark):
    """**Where emphasis that opened at `start` closes**: the next `mark`, `**` or `*`, that follows
    something other than a space -- a right-flanking run, in CommonMark's words -- a code span and
    a backslash's character passed over, a `**` never taken for a `*`; None when none does."""
    position = start
    while position < len(text):
        character = text[position]
        if character == "\\" and position + 1 < len(text):
            position += 2
            continue
        if character == "`":
            run = len(text[position:]) - len(text[position:].lstrip("`"))
            closing = closing_fence(text, position + run, run)
            position = position + run if closing is None else closing + run
            continue
        if text.startswith(mark, position) and position > start and not text[position - 1].isspace():
            if mark == "*" and text.startswith("**", position):
                # A `**` inside an italic run is bold of its own: passed over whole.
                inner = closing_emphasis(text, position + 2, "**")
                position = position + 2 if inner is None else inner + 2
                continue
            return position
        position += 1
    return None


def inline_html(text):
    """**A block's text as HTML** (the module's list of what report.md holds): code spans, bold and
    italic, links, images and backslash escapes; everything else escaped, character by character."""
    parts = []
    position = 0
    while position < len(text):
        character = text[position]
        if character == "\\" and position + 1 < len(text) and text[position + 1] in string.punctuation:
            # CommonMark's backslash escape: the ASCII punctuation character itself.
            parts.append(escape(text[position + 1]))
            position += 2
            continue
        if character == "`":
            run = len(text[position:]) - len(text[position:].lstrip("`"))
            closing = closing_fence(text, position + run, run)
            if closing is None:
                # A run no run as long closes: backticks, as they are.
                parts.append(escape("`" * run))
                position += run
                continue
            parts.append(f"<code>{escape(code_span_text(text[position + run:closing]))}</code>")
            position = closing + run
            continue
        if text.startswith("![", position) or character == "[":
            image = text.startswith("![", position)
            opening = position + (2 if image else 1)
            bracket = closing_bracket(text, opening)
            if bracket is not None and text.startswith("(", bracket + 1):
                end = text.find(")", bracket + 2)
                target = text[bracket + 2:end] if end >= 0 else ""
                if end >= 0 and LINK_TARGET.fullmatch(target):
                    inner = text[opening:bracket]
                    if image:
                        parts.append(image_html(inner, target))
                    else:
                        parts.append(f"<a href=\"{escape(target)}\">{inline_html(inner)}</a>")
                    position = end + 1
                    continue
            parts.append(escape(text[position:opening]))
            position = opening
            continue
        if character == "*":
            mark = "**" if text.startswith("**", position) else "*"
            after = position + len(mark)
            if after < len(text) and not text[after].isspace():
                closing = closing_emphasis(text, after, mark)
                if closing is not None:
                    inner = inline_html(text[after:closing])
                    parts.append(f"<strong>{inner}</strong>" if mark == "**" else f"<em>{inner}</em>")
                    position = closing + len(mark)
                    continue
            parts.append(escape(mark))
            position = after
            continue
        parts.append(escape(character))
        position += 1
    return "".join(parts)


def plain_text(text):
    """**A block's text as a reader sees it**, without its markup: an image's description, a
    heading's text for its anchor. The HTML of [`inline_html`] with its tags taken off and its
    entities read back."""
    return html.unescape(re.sub(r"<[^>]*>", "", inline_html(text)))


def image_html(description, target, size=None):
    """**A chart**: its file in charts/ as an image, described by its title, inside a link to the
    same file, so that a click shows it at its full size. `loading="lazy"`: a browser fetches each
    chart as it comes into view, which keeps a report of a hundred charts quick to open. `size`, the
    chart's (width, height) in CSS pixels when known, reserves its box before it loads, so that a
    jump from the contents lands on its heading; the style still scales it to the page's width."""
    dimensions = f" width=\"{size[0]}\" height=\"{size[1]}\"" if size else ""
    return (f"<a href=\"{escape(target)}\"><img src=\"{escape(target)}\" alt=\"{escape(plain_text(description))}\""
            f"{dimensions} loading=\"lazy\"></a>")


def table_cells(line):
    """**A table row's cells**, as GitHub splits one: at each `|` no backslash escapes, the two
    outside the cells left out, each cell stripped, then each `\\|` the `|` it stands for -- inside a
    code span too, as GitHub takes the backslash off before the span is read."""
    cells = CELL_EDGE.split(line.strip())
    if cells and cells[0].strip() == "":
        cells = cells[1:]
    if cells and cells[-1].strip() == "":
        cells = cells[:-1]
    return [cell.strip().replace("\\|", "|") for cell in cells]


def alignment_class(cell):
    """A column's alignment from its line of dashes, as a class of the page's style: `---:` right,
    `:---:` centre, else none."""
    cell = cell.strip()
    if cell.startswith(":") and cell.endswith(":"):
        return " class=\"centre\""
    if cell.endswith(":"):
        return " class=\"right\""
    return ""


def table_html(lines):
    """**A pipe table**: its header, its alignments and its rows, each cell's text as HTML, a row
    short of cells filled with empty ones and a longer one cut, as GitHub does; inside a box that
    scrolls a wide table on its own."""
    header = table_cells(lines[0])
    alignments = [alignment_class(cell) for cell in table_cells(lines[1])]
    alignments += [""] * (len(header) - len(alignments))
    parts = ["<div class=\"table\"><table>", "<thead><tr>"]
    for cell, alignment in zip(header, alignments):
        parts.append(f"<th{alignment}>{inline_html(cell)}</th>")
    parts.append("</tr></thead>")
    if len(lines) > 2:
        parts.append("<tbody>")
        for line in lines[2:]:
            cells = table_cells(line)
            cells = (cells + [""] * len(header))[:len(header)]
            parts.append("<tr>" + "".join(f"<td{alignment}>{inline_html(cell)}</td>"
                                          for cell, alignment in zip(cells, alignments)) + "</tr>")
        parts.append("</tbody>")
    parts.append("</table></div>")
    return "\n".join(parts)


class Anchors:
    """**Each heading's anchor**, as GitHub gives them: the analyzer's rule for its text, and a
    repeated one numbered `-1`, `-2` and on, the first number not yet taken."""

    def __init__(self, anchor_of):
        self.anchor_of = anchor_of
        self.taken = {}

    def next(self, text):
        slug = self.anchor_of(text)
        anchor = slug
        while anchor in self.taken:
            self.taken[slug] += 1
            anchor = f"{slug}-{self.taken[slug]}"
        self.taken[anchor] = 0
        return anchor


def starts_a_block(lines, number):
    """**Whether a line begins a block of its own**, which ends a paragraph before it: a heading, a
    quote, a list's item, a rule, a table, a chart alone or the folding's HTML."""
    line = lines[number]
    if HEADING.fullmatch(line) or line.startswith(">") or LIST_ITEM.fullmatch(line) or line == "---":
        return True
    if line in ("<details>", "</details>") or SUMMARY.fullmatch(line) or IMAGE_LINE.fullmatch(line):
        return True
    return line.startswith("|") and number + 1 < len(lines) and ALIGNMENTS.fullmatch(lines[number + 1].strip())


def blocks_html(lines, anchors, headings, chart_size):
    """**Markdown's blocks as HTML**, line by line (the module's list of what report.md holds): each
    block's HTML in order. `headings` gathers each heading's (level, text, anchor) for the page's
    contents; a `##` heading opens a section, which the next `#` or `##` heading, the rule or the
    end closes. `chart_size` gives a chart's size from its link ([`render`])."""
    parts = []
    section_open = False
    number = 0
    while number < len(lines):
        line = lines[number]
        if line.strip() == "":
            number += 1
            continue
        heading = HEADING.fullmatch(line)
        if heading is not None:
            level = len(heading.group(1))
            text = plain_text(heading.group(2))
            anchor = anchors.next(text)
            headings.append((level, text, anchor))
            if level <= 2 and section_open:
                parts.append("</section>")
                section_open = False
            if level == 2:
                parts.append("<section>")
                section_open = True
            parts.append(f"<h{level} id=\"{escape(anchor)}\">{inline_html(heading.group(2))}</h{level}>")
            number += 1
            continue
        if line == "---":
            if section_open:
                parts.append("</section>")
                section_open = False
            parts.append("<hr>")
            number += 1
            continue
        if line in ("<details>", "</details>"):
            parts.append(line)
            number += 1
            continue
        summary = SUMMARY.fullmatch(line)
        if summary is not None:
            # The analyzer escaped the summary's text as HTML has it: read back, and escaped again,
            # so that no tag could come through it.
            parts.append(f"<summary>{escape(html.unescape(summary.group(1)))}</summary>")
            number += 1
            continue
        if line.startswith(">"):
            quoted = []
            while number < len(lines) and lines[number].startswith(">"):
                inner = lines[number][1:]
                quoted.append(inner[1:] if inner.startswith(" ") else inner)
                number += 1
            parts.append("<blockquote>\n" + "\n".join(blocks_html(quoted, anchors, headings, chart_size))
                         + "\n</blockquote>")
            continue
        if line.startswith("|") and number + 1 < len(lines) and ALIGNMENTS.fullmatch(lines[number + 1].strip()):
            table = []
            while number < len(lines) and lines[number].startswith("|"):
                table.append(lines[number])
                number += 1
            parts.append(table_html(table))
            continue
        item = LIST_ITEM.fullmatch(line)
        if item is not None:
            # One list of the same mark: a list of `*` after one of `-` is a list of its own.
            mark = item.group(1)
            items = []
            while number < len(lines):
                found = LIST_ITEM.fullmatch(lines[number])
                if found is None or found.group(1) != mark:
                    break
                items.append(f"<li>{inline_html(found.group(2) or '')}</li>")
                number += 1
            parts.append("<ul>\n" + "\n".join(items) + "\n</ul>")
            continue
        image = IMAGE_LINE.fullmatch(line)
        if image is not None and LINK_TARGET.fullmatch(image.group(2)):
            chart = image_html(image.group(1), image.group(2), chart_size(image.group(2)))
            parts.append(f"<p class=\"chart\">{chart}</p>")
            number += 1
            continue
        # A paragraph: this line and those after it up to a blank line or a block's own, joined by
        # a line end, which a browser shows as a space, as CommonMark's soft break is.
        paragraph = [line]
        number += 1
        while number < len(lines) and lines[number].strip() != "" and not starts_a_block(lines, number):
            paragraph.append(lines[number])
            number += 1
        parts.append("<p>" + "\n".join(inline_html(text) for text in paragraph) + "</p>")
    if section_open:
        parts.append("</section>")
    return parts


def contents_html(headings):
    """**The page's contents**: a link to each `##` heading -- the inputs' problems, the experiments,
    the experiments together, each experiment and the loose recordings -- in the report's order;
    nothing with fewer than two."""
    seconds = [(text, anchor) for level, text, anchor in headings if level == 2]
    if len(seconds) < 2:
        return ""
    items = "\n".join(f"<li><a href=\"#{escape(anchor)}\">{escape(text)}</a></li>" for text, anchor in seconds)
    return f"<nav aria-label=\"Contents\">\n<strong>Contents</strong>\n<ul>\n{items}\n</ul>\n</nav>"


def render(markdown, anchor_of, chart_size=lambda target: None):
    """**report.html's text, from report.md's** (the module's list of what it holds): a whole page,
    its title the report's first heading's text, its contents after the report's lead, the
    paragraph under that heading. `anchor_of` is the analyzer's rule for a heading's anchor
    (analyze.py's `heading_anchor`), so that every link of report.md's lands on its heading here
    too. `chart_size` gives a chart's (width, height) in CSS pixels from its link, `charts/<name>`,
    or None when not known, its box then not reserved. The same report.md and charts give the same
    bytes, every line ending with a newline."""
    lines = markdown.split("\n")
    headings = []
    parts = blocks_html(lines, Anchors(anchor_of), headings, chart_size)
    title = headings[0][1] if headings else "Report"
    contents = contents_html(headings)
    if contents:
        # After the lead, the paragraph under the title, or at the top without one.
        place = 0
        for number, part in enumerate(parts):
            if part.startswith("<p>"):
                place = number + 1
                break
            if part.startswith("<section>") or part == "<hr>":
                place = number
                break
        parts.insert(place, contents)
    page = ["<!doctype html>", "<html lang=\"en\">", "<head>", "<meta charset=\"utf-8\">",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">", f"<title>{escape(title)}</title>",
            f"<style>{STYLE}</style>", "</head>", "<body>", "<main>"]
    page += parts
    page += ["</main>", "</body>", "</html>"]
    return "\n".join(page) + "\n"
