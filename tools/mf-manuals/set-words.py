#!/usr/bin/env python3
"""The word behind "$SET" on the page of each directive which has to stand first or cannot be in $SET.

    python3 -I tools/mf-manuals/set-words.py <folder with reference/> > crates/cobaltite-rules/tests/data/set-words.tsv

One line for each directive and each release of Enterprise Developer or Visual COBOL whose page is in reference/micro-focus, found by
the title of the page: name, release, word, page. Some pages of 2.3 have no colon behind "$set", and DOTNET, ILGEN and JVMGEN say
only in their comment that they cannot be in $SET. LIST and PRINT have a place for each form: a fifth column names it (`LIST"filename"`,
`LIST()`, `LIST`). `the_word_of_every_page_is_that_of_the_table_hrcdrhcdir0x` of cobaltite-rules compares the lines with directives/MF.toml.
"""
import glob, html, os, re, sys

KINDS = {'最初の行': 'first', '初期': 'first', 'Initial': 'first', 'INITIAL': 'first', '不可': 'never', 'なし': 'never', 'No': 'never'}
HEADINGS = ('依存', '説明', 'Comments', 'Dependencies', '例', 'Examples', '上位', 'Parent', '関連')


def text(page):
    page = re.sub(r'(?is)<(script|style).*?</\1>', '', page)
    page = re.sub(r'(?i)<(br|p|li|tr|h\d|div|dt|dd|pre|title)[^>]*>|</title>', '\n', page)
    page = html.unescape(re.sub(r'<[^>]+>', '', page)).replace('\ufeff', '')
    return re.sub(r'\n\s*\n+', '\n', re.sub(r'[ \t\r\u3000]+', ' ', page)).strip()


def closing(text, start):
    depth = 0
    for i in range(start, len(text)):
        if text[i] == '(':
            depth += 1
        elif text[i] == ')':
            depth -= 1
            if depth == 0:
                return text[start + 1:i], i + 1
    return None, start


def listings(name, page, release, page_id, lines, seen):
    """The places of the forms of LIST and PRINT, from their `$SET` block and their comment on destination or `()`."""
    m = re.search(r'(?i:\$SET)[ \t]*[:：]?[ \t]*\n', page)
    if not m:
        return
    block = []
    for line in page[m.end():].split('\n'):
        stripped = line.strip()
        if not stripped:
            continue
        if any(stripped.startswith(h) for h in HEADINGS):
            break
        block.append(stripped)
    flat = ' '.join(block)
    words = r'(?<![A-Za-z])(?:None|No|Any)(?![A-Za-z])|どこでも可|任意|不可|なし'
    found = list(re.finditer(words, flat))
    for i, match in enumerate(found):
        word = match[0]
        end = found[i + 1].start() if i + 1 < len(found) else len(flat)
        rest = flat[match.end():end].strip()
        if rest.startswith('('):
            inside, _ = closing(rest, 0)
            tokens = [t.strip() for t in re.split(r'\s+and\s+|\s*および\s*|\s*,\s*', inside or '') if t.strip()]
            tokens = [t[4:].strip() if t.lower().startswith('for ') else t for t in tokens]
        else:
            tokens = [name, 'NO' + name]
        for token in tokens:
            seen.add(token)
            lines.add((name, release, word, page_id, token))
    flat_page = re.sub(r'\s+', ' ', page)
    says_not = re.search(r'cannot use this directive in a \$SET|この指令を \$SET 文で使用できません|使用することはできない', flat_page)
    if says_not:
        word = 'No' if 'cannot use' in says_not[0] else '不可'
        for token in (name + '"filename"', name + '()'):
            if token not in seen:
                seen.add(token)
                lines.add((name, release, word, page_id, token))


def main():
    root = os.path.join(sys.argv[1], 'reference/micro-focus')
    lines = set()
    for edition in os.listdir(root):
        m = re.fullmatch(r'(?:enterprise-developer|visual-cobol)-(\d+\.\d+(?:-u\d)?)-(?:html2-)?(?:ja|en)', edition)
        if not m:
            continue
        release = 'VC-' + m[1].upper()
        for path in glob.glob(os.path.join(root, edition, '*.html')):
            page = text(open(path, encoding='utf-8', errors='replace').read())
            title = page.split('\n')[0]
            name = re.match(r'([A-Z][A-Z0-9-]*)(?= *(?:$|コンパイラ|指令|Compiler|Directive|\())', title)
            if not name:
                continue
            name = name[1]
            page_id = re.sub(r'(_\d)?\.html$', '', os.path.basename(path))
            if name in ('LIST', 'PRINT'):
                listings(name, page, release, page_id, lines, set())
                continue
            said = re.search(r'(?i:\$SET) *[:：]?[ \n]*(%s)\.? *(?:\n|$)' % '|'.join(KINDS), page)
            if said:
                lines.add((name, release, said[1], page_id))
                continue
            if name in ('DOTNET', 'ILGEN', 'JVMGEN'):
                not_allowed = re.search(r'\$SET 文では使用できません|not allowed in the \$SET statement', page, re.I)
                if not_allowed:
                    lines.add((name, release, '不可' if '文では' in not_allowed[0] else 'No', page_id))
    for line in sorted(lines):
        print('\t'.join(line))


main()
