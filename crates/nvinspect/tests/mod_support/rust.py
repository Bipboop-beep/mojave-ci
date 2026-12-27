"""Small Rust reader for the registration and move checks. Offsets refer to source text."""
import re
MARK = re.compile(r'^\s*// Typed from ([\da-fA-F]{8})\b', re.M)
LEX = re.compile(r"""//[^\n]*|/\*|(?:br|cr|r)(\#*)"|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"|
                     b?'(?:\\(?:x[\da-fA-F]{2}|u\{[^}]*\}|.)|[^'\\\n])'""", re.X)
BLOCK = re.compile(r'/\*|\*/')
DELIM = re.compile(r'[(){}\[\];]')
OPEN = {'(':')','{':'}','[':']'}
VIS = r'(?:pub(?:\s*\([^)]*\))?\s+)?'
HEAD = re.compile(VIS+r'(?:(?:unsafe|async|const(?=\s+fn))\s+)*(\w+(?:::\w+)*!?)(?:\s+(?:mut\s+)?(\w+))?')
IMPORT = re.compile(r'\buse\s+([^;]+);')
ADDR = r'(?:0x)?([\da-fA-F]{4}_?[\da-fA-F]{4})'
ENTRY = re.compile(r'(?:\bentry!\s*|(?=\(\s*0x[\da-fA-F_]+,\s*[\w:]+\s+as\s+AbiFn))'
                   r'\(\s*'+ADDR+r'\s*,\s*([\w:]+)')



def clean(s, literals=None):
    """Mask comments and literals without moving delimiters or newlines."""
    parts, pos = ([], 0)
    while (m := LEX.search(s, pos)):
        a, b = m.span()
        if m[0] == '/*':
            level = 1
            while level:
                t = BLOCK.search(s, b)
                if not t:
                    raise ValueError('unclosed block comment')
                level += 1 if t[0] == '/*' else -1
                b = t.end()
        elif m[1] is not None:
            end = '"' + m[1]
            b = s.index(end, b) + len(end)
        if literals is not None and (not m[0].startswith('/')):
            literals.append(s[a:b])
            parts.extend((s[pos:a], f' __literal_{len(literals)} '))
            pos = b
            continue
        parts.extend((s[pos:a], re.sub('[^\n]', ' ', s[a:b])))
        pos = b
    return ''.join(parts) + s[pos:]


def imports(expr, prefix=()):
    """Expand use trees, retaining the original path and local spelling."""
    depth = 0
    start = 0
    for i, c in enumerate(expr + ','):
        depth += (c == '{') - (c == '}')
        if c != ',' or depth:
            continue
        piece = expr[start:i].strip()
        start = i + 1
        if not piece:
            continue
        root, sep, children = piece.partition('{')
        name, _, alias = root.partition(' as ')
        path = prefix + tuple(re.findall('\\w+|\\*', name))
        if sep:
            yield from imports(children.rsplit('}', 1)[0], path)
        elif path:
            if path[-1] == 'self' and len(path) > 1:
                path = path[:-1]
            yield (path, alias.strip() or path[-1])


def end_group(code, start, semi=False):
    """Return the offset after a balanced group or a semicolon-terminated item."""
    stack = []
    for m in DELIM.finditer(code, start):
        c = m[0]
        if c in OPEN:
            stack.append(OPEN[c])
        elif c == ';':
            if not stack:
                return m.end()
        else:
            if not stack or stack.pop() != c:
                raise ValueError(f'unbalanced at {m.start()}')
            if not stack and (not semi) and (c == '}' or code[start] in OPEN):
                return m.end()
    raise ValueError(f'unterminated at {start}')


def parse(s):
    """Inventory top-level items with their attributes, leading comments and line spans."""
    code = clean(s)
    pos = 0
    line = 1
    while pos < len(s):
        start = pos
        while True:
            token = re.compile('\\S').search(code, pos)
            if not token:
                break
            pos = token.start()
            if code[pos] != '#':
                break
            pos = end_group(code, code.index('[', pos))
        if not token:
            return
        head = HEAD.match(code, pos)
        if not head:
            raise ValueError(f'unknown item at {line}')
        key, name = head.groups()
        key = key.split('::')[-1]
        semi = key in ('const', 'static', 'type', 'use')
        if key.endswith('!'):
            opening = re.compile('[({\\[]').search(code, head.end())
            semi = opening[0] != '{'
        end = end_group(code, pos, semi)
        body = code[pos:end]
        names = []
        marks = MARK.findall(s[start:pos])
        if key == 'fn':
            kind = 'table' if name in ('funcs', 'registrations') else 'typed' if marks else 'helper'
        elif key == 'use':
            kind = 'use'
            name = ' '.join(IMPORT.search(body)[1].split())
        elif key in ('struct', 'type', 'enum', 'union', 'trait'):
            kind = 'type'
        elif key in ('const', 'static'):
            kind = key
        elif key == 'impl':
            kind, name = ('other', ' '.join(body.split('{')[0].split()))
        elif key == 'mod':
            kind = 'tests' if name == 'tests' else 'other'
        elif key.endswith('!'):
            kind = 'type' if key == 'layout!' else 'macro'
            names = re.findall('\\bstruct\\s+(\\w+)|/\\s*(\\w+)\\s*:|\\bstatic\\s+(\\w+)', body)
            names = [a or b or c for a, b, c in names]
            if key == 'macro_rules!':
                names = [name]
            name = names[0] if names else key
        else:
            raise ValueError(f'unrecognized {key} at {line}')
        if not name or (marks and kind != 'typed'):
            raise ValueError(f'bad declaration at {line}')
        stop = s.find('\n', end)
        if stop < 0:
            stop = len(s)
        if code[end:stop].strip():
            raise ValueError(f'extra code at {line}')
        stop = min(stop + 1, len(s))
        stop = re.compile('(?:[ \\t]*\\n)*').match(s, stop).end()
        last = line + s[start:stop].count('\n') - int(s[stop - 1] == '\n')
        yield (kind, name, line, last, ','.join(marks) or '-')
        pos, line = (stop, last + 1)
