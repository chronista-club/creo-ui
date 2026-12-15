import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import catalog from '../icons/catalog.json'
import { SHARED, sharedIconData } from '../packages/icons-web/src/generated/catalog'
import { SYSTEM } from '../packages/icons-web/src/registry/system'

const root = resolve(import.meta.dirname, '..')
const read = (path: string) => readFileSync(resolve(root, path), 'utf8')

describe('shared icon catalog', () => {
  test('all platform outputs are fresh', () => {
    const result = Bun.spawnSync(['bun', 'scripts/build-icons.ts', '--check'], { cwd: root })
    expect(result.stderr.toString()).toBe('')
    expect(result.exitCode).toBe(0)
  })

  test('every Web and GPUI glyph preserves the exact canonical SVG path', () => {
    const rust = read('packages/gpui/src/primitives/icon_data.rs')
    const swift = read('packages/swift/Sources/CreoUI/Generated/CreoIconName.swift')
    expect(new Set(catalog.icons.map((icon) => icon.name)).size).toBe(69)
    for (const icon of catalog.icons) {
      const svg = read(`icons/svg/${icon.name}.svg`).trim()
      const body = svg.replace(/^<svg[^>]*>/, '').replace(/<\/svg>$/, '')
      expect(sharedIconData[icon.name as keyof typeof sharedIconData].body).toBe(body)
      expect(rust).toContain(`const ${icon.constant}: &[u8] = br##"${svg}"##;`)
      expect(swift).toContain(`case ${icon.swift} = "${icon.name}"`)
    }
  })

  test('capture actions resolve locally to the same semantic identities', () => {
    expect(SYSTEM.search).toBe(SHARED.search)
    expect(SYSTEM.microphone).toBe(SHARED.microphone)
    expect(SYSTEM.stop).toBe(SHARED.stop)
    expect(SHARED.search).toBe('creo:search')
  })

  test('root and nested Swift packages expose identical sources and tests', () => {
    expect(read('Package.swift')).toBe(
      read('packages/swift/Package.swift')
        .replace('path: "Sources/CreoUI"', 'path: "packages/swift/Sources/CreoUI"')
        .replace('path: "Tests/CreoUITests"', 'path: "packages/swift/Tests/CreoUITests"'),
    )
  })
})
