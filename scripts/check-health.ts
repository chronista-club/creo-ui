/**
 * creo-ui fast self-check (`bun run health` / `mise run health`, < 0.2s)
 *
 * CI の固定バイト数ブロッカーにはせず、手元や節目で一発実行してリポジトリの健康状態を診断する:
 * 1. AGENTS.md / CLAUDE.md 構成と AGENTS.md 内のローカルパス・script 名の実在確認
 * 2. README.md / docs/** 内の相対 Markdown リンク切れ検出
 * 3. Rust バージョン (1.100.1) の .mise.toml / Cargo.toml / GitHub Actions 完全一致
 * 4. Swift / Rust generated ファイルの存在・inner doc/attr 混入なし・tokens/ 更新時刻との鮮度
 * 5. dist/tokens.css (存在時) の単一 :root ブロック宣言数上限 (< 120、Chrome ~150 drop 閾値ガード)
 */
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import path from 'node:path'
import {
  deriveThemeFromProtocol,
  parseThemeProtocolKdl,
  type ThemeProtocolSpec,
  toDtcgThemeJson,
} from '../transforms/protocol-compiler.ts'

const t0 = performance.now()
const ROOT = path.resolve(import.meta.dirname, '..')
const errors: string[] = []
const notes: string[] = []

const read = (rel: string): string => readFileSync(path.join(ROOT, rel), 'utf8')
const walk = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const full = path.join(dir, e.name)
    return e.isDirectory() ? walk(full) : [full]
  })

// 1. AGENTS.md & CLAUDE.md check
const agentsPath = path.join(ROOT, 'AGENTS.md')
const claudePath = path.join(ROOT, 'CLAUDE.md')
if (!existsSync(agentsPath)) {
  errors.push('AGENTS.md が存在しません')
} else {
  const agents = readFileSync(agentsPath, 'utf8')
  const bytes = Buffer.byteLength(agents, 'utf8')
  notes.push(`AGENTS.md: ${bytes} bytes`)
  if (bytes > 6500) {
    notes.push(`⚠ AGENTS.md が ${bytes} bytes に膨張しています (目安 <= 5,000 bytes)`)
  }
  const pkgScripts = new Set(Object.keys(JSON.parse(read('package.json')).scripts ?? {}))
  for (const m of agents.matchAll(/`bun run ([a-z0-9:_-]+)`/g)) {
    if (!pkgScripts.has(m[1])) errors.push(`AGENTS.md: 未定義の bun script \`bun run ${m[1]}\``)
  }
  for (const m of agents.matchAll(
    /`((?:packages|docs|scripts|transforms|\.github)\/[A-Za-z0-9._/-]+)`/g,
  )) {
    const p = m[1].replace(/\/$/, '')
    if (p.includes('*') || p.includes('{')) continue
    if (!existsSync(path.join(ROOT, p)))
      errors.push(`AGENTS.md: 参照パスが存在しません \`${m[1]}\``)
  }
}
if (!existsSync(claudePath) || !read('CLAUDE.md').includes('@AGENTS.md')) {
  errors.push('CLAUDE.md が @AGENTS.md を参照していません')
}

// 2. Relative Markdown link check across README.md, docs/**/*.md, packages/*/README.md
const mdFiles = [
  path.join(ROOT, 'README.md'),
  ...walk(path.join(ROOT, 'docs')).filter((f) => f.endsWith('.md')),
  ...readdirSync(path.join(ROOT, 'packages'))
    .map((d) => path.join(ROOT, 'packages', d, 'README.md'))
    .filter((f) => existsSync(f)),
]
for (const file of mdFiles) {
  const src = readFileSync(file, 'utf8').replace(/```[\s\S]*?```/g, '')
  const dir = path.dirname(file)
  for (const m of src.matchAll(/\[[^\]]*\]\(([^)#\s]+)(?:#[^)]*)?\)/g)) {
    const target = m[1]
    const selfRepo = target.match(
      /^https:\/\/github\.com\/chronista-club\/creo-ui\/(?:blob|tree)\/(?:main|nightly)\/(.+)$/,
    )
    if (selfRepo) {
      if (!existsSync(path.join(ROOT, selfRepo[1]))) {
        errors.push(`${path.relative(ROOT, file)}: 自リポジトリ GitHub リンク切れ -> ${target}`)
      }
      continue
    }
    if (/^(https?:|mailto:|conversation:|file:)/.test(target)) continue
    const resolved = path.resolve(dir, target)
    if (!existsSync(resolved)) {
      errors.push(`${path.relative(ROOT, file)}: リンク切れ -> ${target}`)
    }
  }
}

for (const file of walk(path.join(ROOT, 'apps/site/src')).filter((f) => /\.tsx?$/.test(f))) {
  const src = readFileSync(file, 'utf8')
  for (const m of src.matchAll(
    /https:\/\/github\.com\/chronista-club\/creo-ui\/(?:blob|tree)\/(?:main|nightly)\/([^)#"'`\s]+)/g,
  )) {
    if (!existsSync(path.join(ROOT, m[1]))) {
      errors.push(`${path.relative(ROOT, file)}: 自リポジトリ GitHub リンク切れ -> ${m[1]}`)
    }
  }
}

// 3. Rust toolchain version parity
const miseRust = read('.mise.toml').match(/^rust\s*=\s*"([^"]+)"/m)?.[1]
const rustTargets = [
  ['.mise.toml', miseRust],
  [
    'packages/rust/Cargo.toml',
    read('packages/rust/Cargo.toml').match(/^rust-version\s*=\s*"([^"]+)"/m)?.[1],
  ],
  [
    'packages/gpui/Cargo.toml',
    read('packages/gpui/Cargo.toml').match(/^rust-version\s*=\s*"([^"]+)"/m)?.[1],
  ],
  [
    'packages/inspector/Cargo.toml',
    read('packages/inspector/Cargo.toml').match(/^rust-version\s*=\s*"([^"]+)"/m)?.[1],
  ],
  [
    '.github/workflows/ci.yml',
    read('.github/workflows/ci.yml').match(/toolchain:\s*"([^"]+)"/)?.[1],
  ],
  [
    '.github/workflows/publish-rust.yml',
    read('.github/workflows/publish-rust.yml').match(/toolchain:\s*"([^"]+)"/)?.[1],
  ],
]
for (const [label, ver] of rustTargets) {
  if (!ver || ver !== miseRust) {
    errors.push(`Rust version mismatch: ${label}=${ver ?? 'missing'} (expected ${miseRust})`)
  }
}
notes.push(`Rust toolchain: ${miseRust} (${rustTargets.length}箇所一致)`)

// 4. Protocol KDL -> DTCG freshness & Token generated files & Rust include!() safety
const protocolDir = path.join(ROOT, 'protocol/themes')
if (!existsSync(protocolDir)) {
  errors.push('protocol/themes/ が存在しません')
} else {
  const kdlFiles = readdirSync(protocolDir)
    .filter((f) => f.endsWith('.kdl'))
    .sort()
  const expectedJsonFiles = new Set<string>()
  for (const file of kdlFiles) {
    let spec: ThemeProtocolSpec
    try {
      spec = parseThemeProtocolKdl(readFileSync(path.join(protocolDir, file), 'utf8'))
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      errors.push(`protocol/themes/${file}: KDL パースエラー (${msg})`)
      continue
    }
    if (`${spec.id}.kdl` !== file) {
      errors.push(`protocol/themes/${file}: theme id "${spec.id}" がファイル名と一致しません`)
    }
    for (const mode of ['dark', 'light'] as const) {
      const tid = `${spec.id}-${mode}`
      expectedJsonFiles.add(`${tid}.json`)
      const expected = toDtcgThemeJson(tid, deriveThemeFromProtocol(spec, mode))
      const targetPath = path.join(ROOT, `tokens/color/themes/${tid}.json`)
      const actual = existsSync(targetPath) ? readFileSync(targetPath, 'utf8') : null
      if (actual !== expected) {
        errors.push(
          `tokens/color/themes/${tid}.json が protocol/themes/${file} と乖離しています (\`bun run build\` を実行してください)`,
        )
      }
    }
  }
  const themesOutDir = path.join(ROOT, 'tokens/color/themes')
  if (existsSync(themesOutDir)) {
    for (const existing of readdirSync(themesOutDir).filter((f) => f.endsWith('.json'))) {
      if (!expectedJsonFiles.has(existing)) {
        errors.push(
          `tokens/color/themes/${existing} は孤児ファイルです (対応する protocol/themes/*.kdl がありません)`,
        )
      }
    }
  }
  notes.push(`Protocol: ${kdlFiles.length} KDL themes`)
}

const tokenFiles = walk(path.join(ROOT, 'tokens')).filter((f) => f.endsWith('.json'))
const newestTokenMs = Math.max(...tokenFiles.map((f) => statSync(f).mtimeMs))
const generatedTargets = [
  'packages/swift/Sources/CreoUI/Generated/Tokens.swift',
  'packages/swift/Sources/CreoUI/Generated/Themes.swift',
  'packages/rust/src/generated/tokens.rs',
  'packages/rust/src/generated/themes.rs',
]
for (const rel of generatedTargets) {
  const full = path.join(ROOT, rel)
  if (!existsSync(full)) {
    errors.push(`生成物が欠落しています: ${rel}`)
    continue
  }
  if (rel.endsWith('.rs')) {
    const content = readFileSync(full, 'utf8')
    if (content.includes('#![') || /^\/\/!/m.test(content)) {
      errors.push(`${rel}: include!() 禁止の inner attribute/doc が混入しています`)
    }
  }
  if (statSync(full).mtimeMs + 1000 < newestTokenMs) {
    notes.push(`ℹ ${rel} の更新時刻が tokens/ より古い可能性があります (\`bun run build\` 推奨)`)
  }
}
notes.push(`Tokens: ${tokenFiles.length} JSON files`)

// 5. Chrome :root prop budget check (when dist/tokens.css is built)
const distTokensCss = path.join(ROOT, 'packages/core/dist/tokens.css')
if (existsSync(distTokensCss)) {
  const css = readFileSync(distTokensCss, 'utf8')
  const blocks = [...css.matchAll(/(^|\n):root\s*\{([^}]*)\}/g)]
  const maxProps = Math.max(0, ...blocks.map((b) => (b[2].match(/--[a-z0-9-]+\s*:/g) ?? []).length))
  notes.push(`tokens.css :root blocks: ${blocks.length} (max ${maxProps} props/block, limit 120)`)
  if (maxProps >= 120) {
    errors.push(
      `tokens.css の単一 :root が ${maxProps} props に達しています (Chrome ~150 閾値危険域)`,
    )
  }
}

// 6. Consumer Agent entry coverage (every packages/* has README.md & is indexed in 00-agent-entry.md)
const agentEntryPath = path.join(ROOT, 'docs/guide/00-agent-entry.md')
if (!existsSync(agentEntryPath)) {
  errors.push('docs/guide/00-agent-entry.md が存在しません')
} else {
  const agentEntry = readFileSync(agentEntryPath, 'utf8')
  const pkgDirs = readdirSync(path.join(ROOT, 'packages'), { withFileTypes: true })
    .filter((d) => d.isDirectory() && !d.name.startsWith('.'))
    .map((d) => d.name)
    .sort()
  for (const pkg of pkgDirs) {
    if (!existsSync(path.join(ROOT, 'packages', pkg, 'README.md'))) {
      errors.push(`packages/${pkg}/README.md が欠落しています (Consumer Agent 入口必須)`)
    }
    if (!agentEntry.includes(`packages/${pkg}`)) {
      errors.push(`docs/guide/00-agent-entry.md に packages/${pkg} が未掲載です`)
    }
  }
  notes.push(`Agent entry: ${pkgDirs.length} packages covered`)
}

const elapsedMs = (performance.now() - t0).toFixed(1)
if (errors.length > 0) {
  console.error(`✗ health check failed (${errors.length} issues, ${elapsedMs}ms):`)
  for (const e of errors) console.error(`  - ${e}`)
  process.exit(1)
}
console.log(`✓ creo-ui health OK (${elapsedMs}ms) — ${notes.join(' | ')}`)
