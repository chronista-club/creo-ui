// `@mediapipe/tasks-vision` は実行時に版を公開せず WASM/JS 版不一致が runtime でのみ壊れるため、`MEDIAPIPE_WASM_VERSION` と package.json の依存レンジを照合する
import { readFileSync } from 'node:fs'
import path from 'node:path'

const ROOT = path.resolve(import.meta.dirname, '..')
const SRC = path.join(ROOT, 'packages/vision/src/mediapipe.ts')

const src = readFileSync(SRC, 'utf8')
const m = src.match(/MEDIAPIPE_WASM_VERSION\s*=\s*'([^']+)'/)
if (!m) {
  console.error('✗ MEDIAPIPE_WASM_VERSION が packages/vision/src/mediapipe.ts に見つからない')
  process.exit(1)
}
const wasmVersion = m[1]

const majorsOf = (range: string): string[] =>
  [...range.matchAll(/(\d+)\.\d+\.\d+/g)].map((x) => x[1])

const targets: ReadonlyArray<readonly [string, readonly string[]]> = [
  ['packages/vision/package.json', ['devDependencies', 'peerDependencies']],
  ['apps/site/package.json', ['dependencies']],
]

let failed = false
const wasmMajor = wasmVersion.split('.')[0]

for (const [file, sections] of targets) {
  const pkg = JSON.parse(readFileSync(path.join(ROOT, file), 'utf8')) as Record<
    string,
    Record<string, string> | undefined
  >
  for (const sect of sections) {
    const range = pkg[sect]?.['@mediapipe/tasks-vision']
    if (!range) continue
    const majors = majorsOf(range)
    if (!majors.includes(wasmMajor)) {
      console.error(
        `✗ ${file} [${sect}] = "${range}" は WASM の版 ${wasmVersion} (major ${wasmMajor}) を含まない`,
      )
      failed = true
    }
  }
}

if (failed) {
  console.error(
    '\n  WASM と JS の版が食い違うと実行時にのみ壊れる。' +
      '\n  packages/vision/src/mediapipe.ts の MEDIAPIPE_WASM_VERSION と' +
      '\n  package.json の依存レンジを揃えること。',
  )
  process.exit(1)
}

console.log(`✓ MediaPipe WASM 版 ${wasmVersion} と依存レンジが整合`)
