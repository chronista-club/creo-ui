import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

type ExportTarget = string | { [key: string]: ExportTarget }

interface PackageManifest {
  name: string
  version: string
  private?: boolean
  exports: Record<string, ExportTarget>
}

interface NpmPackResult {
  filename: string
  files: Array<{ path: string }>
}

const root = resolve(import.meta.dirname, '..')
const scratch = mkdtempSync(join(tmpdir(), 'creo-package-install-'))
const archives = join(scratch, 'tarballs')
const consumer = join(scratch, 'consumer')
mkdirSync(archives)
mkdirSync(consumer)
const env: NodeJS.ProcessEnv = { ...process.env, npm_config_cache: join(scratch, 'npm-cache') }
delete env.NODE_PATH

const json = <T>(file: string): T => JSON.parse(readFileSync(file, 'utf8')) as T
const writeJson = (file: string, value: unknown): void =>
  writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`)
const run = (command: string, args: string[], cwd: string, capture = false): string =>
  execFileSync(command, args, {
    cwd,
    env,
    encoding: 'utf8',
    stdio: capture ? 'pipe' : 'inherit',
  }) ?? ''

console.log(`Package consumer: ${scratch}`)
const dependencies: Record<string, string> = {}
const imports: string[] = []
const namespaces: string[] = []
let exportsChecked = 0
for (const directory of readdirSync(join(root, 'packages'))) {
  const packageRoot = join(root, 'packages', directory)
  let manifest: PackageManifest
  try {
    manifest = json<PackageManifest>(join(packageRoot, 'package.json'))
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') continue
    throw error
  }
  if (manifest.private) continue
  const [packed] = JSON.parse(
    run(
      'npm',
      ['pack', '--json', '--ignore-scripts', '--workspaces=false', '--pack-destination', archives],
      packageRoot,
      true,
    ),
  ) as NpmPackResult[]
  dependencies[manifest.name] = `file:../tarballs/${packed.filename}`
  const files = new Set(packed.files.map((file) => file.path))
  const checkTarget = (target: ExportTarget): void => {
    if (typeof target === 'string') {
      assert.ok(
        files.has(target.replace(/^\.\//, '')),
        `${manifest.name}: missing packed export ${target}`,
      )
    } else {
      for (const value of Object.values(target)) checkTarget(value)
    }
  }
  for (const [entry, target] of Object.entries(manifest.exports)) {
    checkTarget(target)
    exportsChecked++
    const specifier = manifest.name + (entry === '.' ? '' : entry.slice(1))
    if (entry.endsWith('.json')) continue
    if (entry.endsWith('.css')) {
      imports.push(`import ${JSON.stringify(specifier)}`)
    } else {
      const namespace = `entry${namespaces.length}`
      imports.push(`import * as ${namespace} from ${JSON.stringify(specifier)}`)
      namespaces.push(namespace)
    }
  }
}
assert.ok(namespaces.length > 0, 'No public JS exports found')
for (const tool of ['typescript', 'vite', 'solid-js', '@solidjs/web']) {
  dependencies[tool] = json<{ version: string }>(
    join(root, 'node_modules', tool, 'package.json'),
  ).version
}
writeJson(join(consumer, 'package.json'), {
  name: 'creo-package-consumer',
  private: true,
  type: 'module',
  dependencies,
  scripts: { typecheck: 'tsc --noEmit', build: 'vite build' },
})
writeJson(join(consumer, 'tsconfig.json'), {
  compilerOptions: {
    target: 'ES2022',
    module: 'ESNext',
    moduleResolution: 'Bundler',
    strict: true,
    skipLibCheck: false,
    lib: ['ES2022', 'DOM'],
    jsx: 'preserve',
    jsxImportSource: '@solidjs/web',
  },
  include: ['main.ts', 'assets.d.ts'],
})
writeFileSync(join(consumer, 'assets.d.ts'), "declare module '*.css'\n")
writeFileSync(
  join(consumer, 'main.ts'),
  `${imports.join('\n')}\ndocument.body.textContent = [${namespaces.join(', ')}].map(entry => Object.keys(entry).join(', ')).join('\\n')\n`,
)
writeFileSync(
  join(consumer, 'index.html'),
  '<!doctype html><html><head><title>Package consumer</title></head><body><script type="module" src="/main.ts"></script></body></html>\n',
)
run('npm', ['install', '--ignore-scripts', '--no-audit', '--no-fund'], consumer)
run('npm', ['run', 'typecheck'], consumer)
run('npm', ['run', 'build'], consumer)

const checkRegistry = `
  import { getIcon } from 'iconify-icon';
  import { SYSTEM } from '@chronista-club/creo-ui-icons/registry/system';
  for (const name of [SYSTEM.search, SYSTEM.microphone, SYSTEM.stop]) {
    if (!getIcon(name)) throw new Error('Unregistered shared icon: ' + name);
  }
`
run('node', ['--input-type=module', '-e', checkRegistry], consumer)

const locked = join(scratch, 'locked-consumer')
mkdirSync(locked)
for (const file of [
  'package.json',
  'package-lock.json',
  'tsconfig.json',
  'assets.d.ts',
  'main.ts',
  'index.html',
]) {
  cpSync(join(consumer, file), join(locked, file))
}
const digest = (file: string): string =>
  createHash('sha256').update(readFileSync(file)).digest('hex')
const lockHash = digest(join(locked, 'package-lock.json'))
run('npm', ['ci', '--ignore-scripts', '--no-audit', '--no-fund'], locked)
assert.equal(digest(join(locked, 'package-lock.json')), lockHash, 'npm ci changed the lockfile')
run('npm', ['run', 'typecheck'], locked)
run('npm', ['run', 'build'], locked)
run('node', ['--input-type=module', '-e', checkRegistry], locked)

// Layout core-only consumer (R16): solid-js / @solidjs/web 無しで純計算 core の導入・型検査・実行を保証
const layoutDep = dependencies['@chronista-club/creo-ui-layout']
assert.ok(layoutDep, 'Missing @chronista-club/creo-ui-layout packed dependency')
const layoutCoreOnly = join(scratch, 'layout-core-only')
mkdirSync(layoutCoreOnly)
writeJson(join(layoutCoreOnly, 'package.json'), {
  name: 'creo-layout-core-only-consumer',
  private: true,
  type: 'module',
  dependencies: {
    '@chronista-club/creo-ui-layout': layoutDep,
    typescript: dependencies.typescript,
  },
  scripts: { typecheck: 'tsc --noEmit' },
})
writeJson(join(layoutCoreOnly, 'tsconfig.json'), {
  compilerOptions: {
    target: 'ES2022',
    module: 'ESNext',
    moduleResolution: 'Bundler',
    strict: true,
    skipLibCheck: false,
    lib: ['ES2022'],
  },
  include: ['core-only.ts'],
})
writeFileSync(
  join(layoutCoreOnly, 'core-only.ts'),
  `import { EMPTY_LAYOUT, parseNotation, resolve } from '@chronista-club/creo-ui-layout'
const parsed = parseNotation('left | right')
const resolved = resolve({ structure: parsed.structure, attention: { left: 1, right: 1 } })
if (!resolved.left || !resolved.right || !EMPTY_LAYOUT) {
  throw new Error('Layout core resolve failed')
}
`,
)
run(
  'npm',
  ['install', '--ignore-scripts', '--no-audit', '--no-fund', '--omit=peer'],
  layoutCoreOnly,
)
run('npm', ['run', 'typecheck'], layoutCoreOnly)
run(
  'node',
  [
    '--input-type=module',
    '-e',
    "import { parseNotation, resolve } from '@chronista-club/creo-ui-layout'; const r = resolve({ structure: parseNotation('a | b').structure, attention: { a: 1, b: 1 } }); if (r.a.rect.w <= 0 || r.b.rect.w <= 0) throw new Error('bad rect');",
  ],
  layoutCoreOnly,
)

console.log(
  `PASS: ${exportsChecked} packed exports; fresh install, locked reinstall, and Solid-free layout core consumer all pass`,
)
