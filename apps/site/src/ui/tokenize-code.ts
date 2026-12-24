export type CodeTokenKind =
  | 'plain'
  | 'comment'
  | 'string'
  | 'keyword'
  | 'tag'
  | 'attr'
  | 'type'
  | 'func'
  | 'var'
  | 'number'
  | 'punct'

export interface CodeToken {
  kind: CodeTokenKind
  text: string
}

const KEYWORDS = new Set([
  'import',
  'from',
  'export',
  'default',
  'function',
  'return',
  'const',
  'let',
  'var',
  'type',
  'interface',
  'extends',
  'implements',
  'new',
  'if',
  'else',
  'for',
  'of',
  'in',
  'async',
  'await',
  'true',
  'false',
  'null',
  'undefined',
  'pub',
  'fn',
  'struct',
  'enum',
  'impl',
  'use',
  'mod',
  'mut',
  'crate',
  'public',
  'private',
  'extension',
  'static',
  'func',
  'bun',
  'bunx',
  'npm',
  'pnpm',
  'yarn',
  'cargo',
  'mise',
  'add',
  'install',
  'run',
])

const PRIMITIVE_TYPES = new Set([
  'string',
  'number',
  'boolean',
  'void',
  'unknown',
  'never',
  'u8',
  'u16',
  'u32',
  'u64',
  'usize',
  'i32',
  'i64',
  'f32',
  'f64',
  'str',
])

const MASTER_RE = new RegExp(
  [
    // 1. HTML / Block / Line / Shell comments
    '(?<comment><!--[\\s\\S]*?-->|\\/\\*[\\s\\S]*?\\*\\/|(?<![:\\w])\\/\\/[^\\n]*|#(?=\\s|$)[^\\n]*)',
    // 2. Strings (double, single, template literal)
    '(?<string>"(?:[^"\\\\\\n]|\\\\.)*"|\'(?:[^\'\\\\\\n]|\\\\.)*\'|`(?:[^`\\\\]|\\\\.)*`)',
    // 3. HTML / JSX opening & closing tags + TOML section headers + CSS selectors
    '(?<tag>(?<![A-Za-z0-9_])<\\/?[A-Za-z][A-Za-z0-9._-]*|\\[[a-zA-Z_][a-zA-Z0-9_.-]*\\]|(?:^|(?<=[\\s,{]))\\.[a-zA-Z_-][a-zA-Z0-9_-]*(?=[\\s,{:\\[>+~])|:[a-zA-Z-]+(?=\\s*[{,]))',
    // 4. Scoped packages / decorators / CSS custom properties
    '(?<var>@[a-zA-Z0-9_-]+(?:\\/[a-zA-Z0-9._-]+)*|--[a-zA-Z0-9_-]+)',
    // 5. HTML/JSX attributes (attr=) & CSS/object/type keys (key:)
    '(?<attr>\\b[a-zA-Z_:][a-zA-Z0-9_.:-]*(?==(?!=|>))|(?<!:)\\b[a-zA-Z_-][a-zA-Z0-9_-]*(?=\\s*:(?!:)))',
    // 6. Numeric literals (+ CSS units)
    '(?<number>\\b\\d+(?:\\.\\d+)?(?:px|rem|em|ms|s|%|vh|vw|deg|fr)?\\b)',
    // 7. Function / method / CSS function calls
    '(?<func>\\b[a-zA-Z_][a-zA-Z0-9_-]*(?=\\s*\\())',
    // 8. Identifiers / keywords / PascalCase types
    '(?<ident>\\b[A-Za-z_][A-Za-z0-9_-]*\\b)',
    // 9. Punctuation & operators
    '(?<punct>=>|\\/>|[{}()\\[\\];,.:=<>+*/|&?!-]+)',
  ].join('|'),
  'gm',
)

export function tokenizeCode(source: string): CodeToken[] {
  const out: CodeToken[] = []
  let last = 0

  const push = (kind: CodeTokenKind, text: string) => {
    if (!text) return
    const prev = out[out.length - 1]
    if (prev && prev.kind === kind) {
      prev.text += text
    } else {
      out.push({ kind, text })
    }
  }

  MASTER_RE.lastIndex = 0
  for (let m = MASTER_RE.exec(source); m !== null; m = MASTER_RE.exec(source)) {
    if (m.index > last) {
      push('plain', source.slice(last, m.index))
    }
    const g = m.groups ?? {}
    const raw = m[0]
    if (g.comment !== undefined) {
      push('comment', raw)
    } else if (g.string !== undefined) {
      push('string', raw)
    } else if (g.tag !== undefined) {
      push('tag', raw)
    } else if (g.var !== undefined) {
      push('var', raw)
    } else if (g.attr !== undefined) {
      push('attr', raw)
    } else if (g.number !== undefined) {
      push('number', raw)
    } else if (g.func !== undefined) {
      push(KEYWORDS.has(raw) ? 'keyword' : 'func', raw)
    } else if (g.ident !== undefined) {
      if (KEYWORDS.has(raw)) {
        push('keyword', raw)
      } else if (PRIMITIVE_TYPES.has(raw) || /^[A-Z]/.test(raw)) {
        push('type', raw)
      } else {
        push('plain', raw)
      }
    } else if (g.punct !== undefined) {
      push(raw === '/>' ? 'tag' : 'punct', raw)
    } else {
      push('plain', raw)
    }
    last = m.index + raw.length
  }

  if (last < source.length) {
    push('plain', source.slice(last))
  }
  return out
}
