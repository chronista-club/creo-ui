// `--_<component>__<knob>` 規約を検査: `<component>` は実在する `.creo-<component>` と一致必須 (editor-host が `__` 分割のみで所属 component を一意決定するため)
import { readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'

const ROOT = path.resolve(import.meta.dirname, '..')
const CSS_DIR = path.join(ROOT, 'packages/core/src/components')

const files = readdirSync(CSS_DIR).filter((f) => f.endsWith('.css'))
const sources = new Map(files.map((f) => [f, readFileSync(path.join(CSS_DIR, f), 'utf8')]))
const stripComments = (s: string): string => s.replace(/\/\*[\s\S]*?\*\//g, '')

const definedClasses = new Set(
  [...stripComments([...sources.values()].join('\n')).matchAll(/\.creo-([a-z0-9-]+)/g)].map(
    (m) => m[1].split('--')[0],
  ),
)

const errors: string[] = []
const knobsByComponent = new Map<string, Set<string>>()

for (const [file, src] of sources) {
  const lines = src.split('\n')
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/--_([a-z0-9_-]+)/g)) {
      const name = m[1]
      const where = `${file}:${i + 1}`

      const generic = name.endsWith('__') || name.endsWith('__*')
      const parts = name.split('__')

      if (parts.length !== 2) {
        errors.push(
          `${where}: --_${name} — 規約 --_<component>__<knob> に合いません (__ 区切りが ${parts.length - 1} 個)`,
        )
        continue
      }
      const [component, knob] = parts
      if (!definedClasses.has(component)) {
        errors.push(
          `${where}: --_${name} — 対応する .creo-${component} が存在しません (class 名と揃えてください)`,
        )
        continue
      }
      if (!generic && !knob) {
        errors.push(`${where}: --_${name} — knob 名が空です`)
      }
    }
  })

  for (const m of stripComments(src).matchAll(/var\(--_([a-z0-9_-]+)\s*,/g)) {
    const [component, knob] = m[1].split('__')
    if (!component || !knob) continue
    let set = knobsByComponent.get(component)
    if (!set) {
      set = new Set<string>()
      knobsByComponent.set(component, set)
    }
    set.add(knob)
  }
}

if (errors.length > 0) {
  console.error(`✗ tweak var 命名規約の違反 ${errors.length} 件\n`)
  for (const e of errors) console.error(`  ${e}`)
  console.error('\n規約: --_<component>__<knob> — <component> は実在する .creo-<component> と一致')
  process.exit(1)
}

const componentCount = knobsByComponent.size
const knobCount = [...knobsByComponent.values()].reduce((n, s) => n + s.size, 0)
console.log(
  `✓ tweak var 規約 OK (${componentCount} component / ${knobCount} knob、class ${definedClasses.size})`,
)
