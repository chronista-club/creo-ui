/**
 * Compile `protocol/themes/*.kdl` (Creo Theme Protocol v1 SSOT)
 * into `tokens/color/themes/{id}-{dark,light}.json` (W3C DTCG intermediate layer).
 *
 * Pass `--check` to verify that `tokens/color/themes/*.json` are 100% fresh without writing.
 */
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  unlinkSync,
  writeFileSync,
} from 'node:fs'
import path from 'node:path'
import {
  deriveThemeFromProtocol,
  parseThemeProtocolKdl,
  type ThemeProtocolSpec,
  toDtcgThemeJson,
} from '../transforms/protocol-compiler.ts'

const ROOT = path.resolve(import.meta.dirname, '..')
const PROTOCOL_DIR = path.join(ROOT, 'protocol/themes')
const OUT_DIR = path.join(ROOT, 'tokens/color/themes')
const checkOnly = process.argv.includes('--check')

if (!existsSync(PROTOCOL_DIR)) {
  console.error(`✗ protocol directory missing: ${PROTOCOL_DIR}`)
  process.exit(1)
}

mkdirSync(OUT_DIR, { recursive: true })
const kdlFiles = readdirSync(PROTOCOL_DIR)
  .filter((f) => f.endsWith('.kdl'))
  .sort()

if (kdlFiles.length === 0) {
  console.error(`✗ no .kdl files found in ${PROTOCOL_DIR}`)
  process.exit(1)
}

// Phase 1: Parse & validate all KDL manifests before touching disk
const plannedWrites = new Map<string, string>()
for (const file of kdlFiles) {
  const full = path.join(PROTOCOL_DIR, file)
  let spec: ThemeProtocolSpec
  try {
    spec = parseThemeProtocolKdl(readFileSync(full, 'utf8'))
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    console.error(`✗ Failed to parse protocol/themes/${file}: ${msg}`)
    process.exit(1)
  }
  if (`${spec.id}.kdl` !== file) {
    console.error(
      `✗ protocol/themes/${file}: theme id "${spec.id}" must match filename "${file.replace(/\.kdl$/, '')}"`,
    )
    process.exit(1)
  }
  for (const mode of ['dark', 'light'] as const) {
    const themeId = `${spec.id}-${mode}`
    const derived = deriveThemeFromProtocol(spec, mode)
    plannedWrites.set(`${themeId}.json`, toDtcgThemeJson(themeId, derived))
  }
}

// Phase 2: Check or write outputs & prune orphaned JSON files
const drift: string[] = []
const existingJsons = readdirSync(OUT_DIR).filter((f) => f.endsWith('.json'))

for (const [outFile, json] of plannedWrites.entries()) {
  const outPath = path.join(OUT_DIR, outFile)
  const current = existsSync(outPath) ? readFileSync(outPath, 'utf8') : null
  if (checkOnly) {
    if (current !== json) {
      drift.push(`tokens/color/themes/${outFile} is out of sync with protocol/themes/`)
    }
  } else if (current !== json) {
    writeFileSync(outPath, json, 'utf8')
  }
}

for (const existing of existingJsons) {
  if (!plannedWrites.has(existing)) {
    if (checkOnly) {
      drift.push(`tokens/color/themes/${existing} is orphaned (no matching protocol/themes/*.kdl)`)
    } else {
      unlinkSync(path.join(OUT_DIR, existing))
    }
  }
}

if (checkOnly) {
  if (drift.length > 0) {
    console.error(`✗ Theme protocol drift (${drift.length} files):`)
    for (const d of drift) console.error(`  - ${d}`)
    process.exit(1)
  }
  console.log(`✓ Theme protocol fresh (${kdlFiles.length} KDL -> ${plannedWrites.size} DTCG JSON)`)
} else {
  console.log(
    `✓ Compiled ${kdlFiles.length} KDL themes -> ${plannedWrites.size} DTCG JSON files in tokens/color/themes/`,
  )
}
