// Site (apps/site) 内の specifier / .creo-* class / CSS custom property / data-* 属性=値 を実定義と照合する (`packages/core/dist/` build 済み前提)
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'

const ROOT = path.resolve(import.meta.dirname, '..')
const rel = (p: string): string => path.relative(ROOT, p)

const distCss = path.join(ROOT, 'packages/core/dist/tokens.css')
if (!existsSync(distCss)) {
  console.error(
    '✗ packages/core/dist/tokens.css がありません — 先に `bun run build:web` を実行してください',
  )
  process.exit(2)
}

const walk = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const full = path.join(dir, e.name)
    return e.isDirectory() ? walk(full) : [full]
  })

const validSpecifiers = new Set<string>()
for (const dir of readdirSync(path.join(ROOT, 'packages'), { withFileTypes: true })) {
  if (!dir.isDirectory()) continue
  const pkgPath = path.join(ROOT, 'packages', dir.name, 'package.json')
  if (!existsSync(pkgPath)) continue
  const pkg = JSON.parse(readFileSync(pkgPath, 'utf-8')) as {
    name?: string
    exports?: Record<string, unknown>
  }
  if (!pkg.name) continue
  validSpecifiers.add(pkg.name)
  for (const key of Object.keys(pkg.exports ?? {})) {
    if (key !== '.') validSpecifiers.add(path.posix.join(pkg.name, key.replace(/^\.\//, '')))
  }
}

const componentCssDir = path.join(ROOT, 'packages/core/src/components')
const componentCss = readdirSync(componentCssDir)
  .filter((f) => f.endsWith('.css'))
  .map((f) => readFileSync(path.join(componentCssDir, f), 'utf-8'))
  .join('\n')
const allCss = [
  componentCss,
  readFileSync(distCss, 'utf-8'),
  readFileSync(path.join(ROOT, 'packages/core/src/utilities.css'), 'utf-8'),
  readFileSync(path.join(ROOT, 'apps/site/src/styles/docs.css'), 'utf-8'),
].join('\n')

const definedClasses = new Set([...allCss.matchAll(/\.(creo-[a-z0-9-]+)/g)].map((m) => m[1]))
const definedVars = new Set([...allCss.matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1]))

const cssDataAttrs = new Set([...componentCss.matchAll(/\[data-([a-z0-9-]+)/g)].map((m) => m[1]))
const cssDataPairs = new Set(
  [...componentCss.matchAll(/\[data-([a-z0-9-]+)\s*=\s*"([^"]*)"/g)].map((m) => `${m[1]}=${m[2]}`),
)
const bareAttr = (attr: string): boolean =>
  new RegExp(`\\[data-${attr}\\](?!\\s*=)`).test(componentCss)

const ATTR_IGNORE = new Set(['editor-fields', 'editor-mode', 'theme', 'delay', 'testid'])

const findings: string[] = []
const files = walk(path.join(ROOT, 'apps/site/src')).filter((f) => /\.tsx?$/.test(f))

for (const file of files) {
  const src = readFileSync(file, 'utf-8')
  const lines = src.split('\n')

  lines.forEach((line, i) => {
    const at = `${rel(file)}:${i + 1}`

    for (const m of line.matchAll(/['"`](@chronista-club\/[^'"`]+)['"`]/g)) {
      if (!validSpecifiers.has(m[1])) findings.push(`${at}  存在しない specifier: ${m[1]}`)
    }

    for (const m of line.matchAll(/class(?:Name)?=["'`]([^"'`]*creo-[^"'`]*)["'`]/g)) {
      for (const cls of m[1].split(/\s+/)) {
        if (cls.startsWith('creo-') && !definedClasses.has(cls))
          findings.push(`${at}  未定義 class: .${cls}`)
      }
    }

    // wildcard 例示 (`var(--color-*)`) と demo 用 private var (`--_*` / `--demo-*`) を除外
    for (const m of line.matchAll(/var\((--[a-z0-9-]*[a-z0-9])(?=[),\s])/g)) {
      const v = m[1]
      if (v.startsWith('--_') || v.startsWith('--demo-')) continue
      if (!definedVars.has(v)) findings.push(`${at}  未定義 custom property: ${v}`)
    }

    const near = `${lines[i - 1] ?? ''}\n${line}`
    if (!/creo-[a-z-]+/.test(near)) return
    for (const m of line.matchAll(/\sdata-([a-z0-9-]+)\s*=\s*(["{])([^"}]*)["}]?/g)) {
      const [, attr, delim, rawVal] = m
      if (ATTR_IGNORE.has(attr)) continue
      if (!cssDataAttrs.has(attr)) {
        findings.push(`${at}  CSS に無い data 属性: data-${attr}="${rawVal}"`)
        continue
      }
      if (delim === '{') continue
      const val = rawVal.trim()
      if (!val || /[(){}$]/.test(val)) continue
      if (!cssDataPairs.has(`${attr}=${val}`) && !bareAttr(attr))
        findings.push(`${at}  CSS に無い 属性=値: data-${attr}="${val}"`)
    }
  })
}

if (findings.length === 0) {
  console.log(
    `✓ docs drift なし (${files.length} files / class ${definedClasses.size} / var ${definedVars.size} / data 属性 ${cssDataAttrs.size})`,
  )
  process.exit(0)
}

console.error(`✗ docs drift ${findings.length} 件:`)
for (const f of findings) console.error(`  ${f}`)
process.exit(1)
