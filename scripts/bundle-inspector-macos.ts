#!/usr/bin/env bun
/**
 * Build, sign, and optionally install standalone `Creo Inspector.app` on macOS.
 *
 * Design policy (`mem_1CiQ7eksKhF9jeZD66GDqE`):
 * - Uses the official repository brand icon (`assets/brand/icon.svg`) wrapped in a standard
 *   Apple HIG 1024×1024 (`824×824` artwork @ `(100, 100)`) squircle canvas to generate `icon.icns`.
 * - Decoupled from `creo-ui` npm / crates.io library releases (`release-tag.yml`):
 *   `Creo Inspector.app` is built & installed/packaged on its own independent track
 *   (`mise run inspector:app` / `mise run inspector:install` / `mise run inspector:zip`).
 */

import { spawnSync } from 'node:child_process'
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'

export const INSPECTOR_APP_NAME = 'Creo Inspector'
export const INSPECTOR_BUNDLE_DIR_NAME = 'Creo Inspector.app'
export const INSPECTOR_BUNDLE_ID = 'tech.anycreative.creo-inspector'
export const INSPECTOR_EXECUTABLE_NAME = 'creo-inspector'

export const ICNS_CHUNK_SPECS: ReadonlyArray<readonly [tag: string, size: number]> = [
  ['icp4', 16],
  ['icp5', 32],
  ['icp6', 64],
  ['ic07', 128],
  ['ic08', 256],
  ['ic09', 512],
  ['ic10', 1024],
  ['ic11', 32],
  ['ic12', 64],
  ['ic13', 256],
  ['ic14', 512],
]

export interface InspectorPlistOptions {
  version: string
  commitSha?: string
  minimumSystemVersion?: string
}

export function xmlEscape(raw: string): string {
  return raw
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&apos;')
}

/**
 * Wrap the canonical full-bleed `assets/brand/icon.svg` inside a transparent `1024×1024`
 * Apple HIG macOS app icon canvas (`824×824` centered at `x=100, y=100`).
 */
export function buildMacosPaddedIconSvg(sourceSvg: string): string {
  const trimmed = sourceSvg.trim()
  const openMatch = trimmed.match(/<svg\b[^>]*>/i)
  const closeIdx = trimmed.toLowerCase().lastIndexOf('</svg>')
  if (!openMatch || openMatch.index === undefined || closeIdx < 0) {
    throw new Error('Invalid brand SVG: missing <svg>...</svg> root element')
  }
  const viewBoxMatch = openMatch[0].match(/\bviewBox\s*=\s*["']([^"']+)["']/i)
  const viewBox = viewBoxMatch?.[1] ?? '0 0 100 100'
  const innerBody = trimmed.slice(openMatch.index + openMatch[0].length, closeIdx).trim()

  return [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024" fill="none">',
    `  <svg x="100" y="100" width="824" height="824" viewBox="${xmlEscape(viewBox)}" fill="none">`,
    `    ${innerBody}`,
    '  </svg>',
    '</svg>',
    '',
  ].join('\n')
}

/**
 * Assemble a binary Apple `.icns` container from PNG buffers keyed by pixel size
 * (`16, 32, 64, 128, 256, 512, 1024`).
 */
export function packIcnsFromPngs(pngBySize: ReadonlyMap<number, Uint8Array>): Uint8Array {
  const pngMagic = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
  const chunks: Uint8Array[] = []
  let totalLen = 8

  for (const [tag, size] of ICNS_CHUNK_SPECS) {
    const payload = pngBySize.get(size)
    if (!payload || payload.byteLength < 8) {
      throw new Error(`Missing PNG payload for macOS icon size ${size}px (chunk ${tag})`)
    }
    for (let i = 0; i < pngMagic.length; i += 1) {
      if (payload[i] !== pngMagic[i]) {
        throw new Error(`Payload for ${size}px (${tag}) is not a valid PNG header`)
      }
    }
    const chunkLen = 8 + payload.byteLength
    const chunk = new Uint8Array(chunkLen)
    for (let i = 0; i < 4; i += 1) {
      chunk[i] = tag.charCodeAt(i)
    }
    new DataView(chunk.buffer).setUint32(4, chunkLen, false)
    chunk.set(payload, 8)
    chunks.push(chunk)
    totalLen += chunkLen
  }

  const out = new Uint8Array(totalLen)
  out[0] = 'i'.charCodeAt(0)
  out[1] = 'c'.charCodeAt(0)
  out[2] = 'n'.charCodeAt(0)
  out[3] = 's'.charCodeAt(0)
  new DataView(out.buffer).setUint32(4, totalLen, false)

  let offset = 8
  for (const chunk of chunks) {
    out.set(chunk, offset)
    offset += chunk.byteLength
  }
  return out
}

/**
 * Generate `Contents/Info.plist` for GPUI 0.3 `Creo Inspector.app`.
 */
export function buildInspectorInfoPlist(opts: InspectorPlistOptions): string {
  const version = xmlEscape(opts.version.trim() || '0.1.0')
  const minSys = xmlEscape(opts.minimumSystemVersion?.trim() || '13.0')
  const commitLine = opts.commitSha?.trim()
    ? `  <key>CreoInspectorCommit</key><string>${xmlEscape(opts.commitSha.trim())}</string>\n`
    : ''

  return (
    `<?xml version="1.0" encoding="UTF-8"?>\n` +
    `<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n` +
    `<plist version="1.0"><dict>\n` +
    `  <key>CFBundleName</key><string>${xmlEscape(INSPECTOR_APP_NAME)}</string>\n` +
    `  <key>CFBundleDisplayName</key><string>${xmlEscape(INSPECTOR_APP_NAME)}</string>\n` +
    `  <key>CFBundleIdentifier</key><string>${xmlEscape(INSPECTOR_BUNDLE_ID)}</string>\n` +
    `  <key>CFBundleExecutable</key><string>${xmlEscape(INSPECTOR_EXECUTABLE_NAME)}</string>\n` +
    `  <key>CFBundleVersion</key><string>${version}</string>\n` +
    `  <key>CFBundleShortVersionString</key><string>${version}</string>\n` +
    `  <key>CFBundlePackageType</key><string>APPL</string>\n` +
    `  <key>CFBundleIconFile</key><string>icon</string>\n` +
    `  <key>NSPrincipalClass</key><string>GPUIApplication</string>\n` +
    `  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>\n` +
    `  <key>LSMinimumSystemVersion</key><string>${minSys}</string>\n` +
    `  <key>NSHighResolutionCapable</key><true/>\n` +
    commitLine +
    `</dict></plist>\n`
  )
}

export function readInspectorCargoVersion(cargoTomlText: string): string {
  const match = cargoTomlText.match(/^\s*version\s*=\s*"([^"]+)"/m)
  if (!match?.[1]) {
    throw new Error('Could not parse version from packages/inspector/Cargo.toml')
  }
  return match[1].trim()
}

function runChecked(cmd: string, args: string[], cwd?: string): void {
  const res = spawnSync(cmd, args, {
    cwd,
    stdio: 'inherit',
  })
  if (res.error) {
    throw res.error
  }
  if (res.status !== 0) {
    throw new Error(`Command failed (exit ${res.status}): ${cmd} ${args.join(' ')}`)
  }
}

function findResvgBinary(): string | null {
  for (const candidate of ['/opt/homebrew/bin/resvg', '/usr/local/bin/resvg', 'resvg']) {
    const probe = spawnSync(candidate, ['--version'], { stdio: 'ignore' })
    if (probe.status === 0) {
      return candidate
    }
  }
  return null
}

function renderMacosIconPngs(paddedSvg: string): Map<number, Uint8Array> {
  const sizes = [16, 32, 64, 128, 256, 512, 1024]
  const tmpDir = mkdtempSync(join(tmpdir(), 'creo-inspector-icon-'))
  try {
    const svgPath = join(tmpDir, 'icon-macos.svg')
    writeFileSync(svgPath, paddedSvg, 'utf8')
    const pngBySize = new Map<number, Uint8Array>()
    const resvg = findResvgBinary()

    if (resvg) {
      for (const size of sizes) {
        const outPng = join(tmpDir, `mac-${size}.png`)
        runChecked(resvg, ['--width', String(size), '--height', String(size), svgPath, outPng])
        pngBySize.set(size, new Uint8Array(readFileSync(outPng)))
      }
      return pngBySize
    }

    // Built-in macOS fallback (`qlmanage` + `sips`) when `resvg` is not installed
    runChecked('/usr/bin/qlmanage', ['-t', '-s', '1024', '-o', tmpDir, svgPath])
    const masterPng = join(tmpDir, 'icon-macos.svg.png')
    if (!existsSync(masterPng)) {
      throw new Error('Neither `resvg` nor macOS `qlmanage` produced a 1024px master PNG')
    }
    pngBySize.set(1024, new Uint8Array(readFileSync(masterPng)))
    for (const size of sizes) {
      if (size === 1024) continue
      const outPng = join(tmpDir, `mac-${size}.png`)
      runChecked('/usr/bin/sips', ['-z', String(size), String(size), masterPng, '--out', outPng])
      pngBySize.set(size, new Uint8Array(readFileSync(outPng)))
    }
    return pngBySize
  } finally {
    rmSync(tmpDir, { recursive: true, force: true })
  }
}

interface CliFlags {
  install: boolean
  installDir: string | null
  skipCargo: boolean
  zip: boolean
}

function parseFlags(argv: string[]): CliFlags {
  let install = false
  let installDir: string | null = null
  let skipCargo = false
  let zip = false

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]
    if (arg === '--install') {
      install = true
    } else if (arg === '--skip-cargo') {
      skipCargo = true
    } else if (arg === '--zip') {
      zip = true
    } else if (arg === '--install-dir') {
      const val = argv[i + 1]
      if (!val) throw new Error('--install-dir requires a directory path')
      installDir = resolve(val)
      install = true
      i += 1
    } else if (arg?.startsWith('--install-dir=')) {
      installDir = resolve(arg.slice('--install-dir='.length))
      install = true
    } else if (arg === '-h' || arg === '--help') {
      console.log(
        [
          'Usage: bun scripts/bundle-inspector-macos.ts [options]',
          '',
          'Options:',
          '  --install             Install Creo Inspector.app into /Applications (or ~/Applications fallback)',
          '  --install-dir <DIR>   Install Creo Inspector.app into a custom directory',
          '  --zip                 Also package CreoInspector-macos-arm64.zip for standalone distribution',
          '  --skip-cargo          Reuse existing packages/inspector/target/release/creo-inspector binary',
        ].join('\n'),
      )
      process.exit(0)
    } else {
      throw new Error(`Unknown option: ${arg}`)
    }
  }
  return { install, installDir, skipCargo, zip }
}

function resolveDefaultInstallDir(): string {
  const sysApps = '/Applications'
  const probe = spawnSync('/bin/test', ['-w', sysApps])
  if (probe.status === 0) {
    return sysApps
  }
  const home = process.env.HOME
  if (!home) {
    throw new Error('/Applications is not writable and $HOME is unset')
  }
  const userApps = join(home, 'Applications')
  mkdirSync(userApps, { recursive: true })
  return userApps
}

function main(): void {
  if (process.platform !== 'darwin') {
    throw new Error('Creo Inspector.app bundler requires macOS (darwin)')
  }

  const flags = parseFlags(process.argv.slice(2))
  const repoRoot = resolve(dirname(new URL(import.meta.url).pathname), '..')
  const inspectorDir = join(repoRoot, 'packages', 'inspector')
  const cargoTomlPath = join(inspectorDir, 'Cargo.toml')
  const brandSvgPath = join(repoRoot, 'assets', 'brand', 'icon.svg')

  const version = readInspectorCargoVersion(readFileSync(cargoTomlPath, 'utf8'))
  const shaProbe = spawnSync('git', ['rev-parse', '--short', 'HEAD'], {
    cwd: repoRoot,
    encoding: 'utf8',
  })
  const commitSha = shaProbe.status === 0 ? shaProbe.stdout.trim() : undefined

  if (!flags.skipCargo) {
    console.log(`→ Building creo-inspector v${version} (--release)...`)
    runChecked('cargo', ['build', '--release'], inspectorDir)
  }

  const binPath = join(inspectorDir, 'target', 'release', INSPECTOR_EXECUTABLE_NAME)
  if (!existsSync(binPath)) {
    throw new Error(`Release binary not found at ${binPath}`)
  }

  console.log('→ Generating macOS icon.icns from assets/brand/icon.svg...')
  const rawSvg = readFileSync(brandSvgPath, 'utf8')
  const paddedSvg = buildMacosPaddedIconSvg(rawSvg)
  const pngBySize = renderMacosIconPngs(paddedSvg)
  const icnsBytes = packIcnsFromPngs(pngBySize)

  const outRoot = join(inspectorDir, 'target', 'macos')
  const appDir = join(outRoot, INSPECTOR_BUNDLE_DIR_NAME)
  const contentsDir = join(appDir, 'Contents')
  const macosDir = join(contentsDir, 'MacOS')
  const resourcesDir = join(contentsDir, 'Resources')

  rmSync(appDir, { recursive: true, force: true })
  mkdirSync(macosDir, { recursive: true })
  mkdirSync(resourcesDir, { recursive: true })

  const bundledBinPath = join(macosDir, INSPECTOR_EXECUTABLE_NAME)
  copyFileSync(binPath, bundledBinPath)
  chmodSync(bundledBinPath, 0o755)

  writeFileSync(join(resourcesDir, 'icon.icns'), icnsBytes)
  writeFileSync(
    join(contentsDir, 'Info.plist'),
    buildInspectorInfoPlist({ version, commitSha }),
    'utf8',
  )

  console.log('→ Ad-hoc signing Creo Inspector.app...')
  runChecked('/usr/bin/codesign', ['--force', '--deep', '--sign', '-', appDir])
  runChecked('/usr/bin/codesign', ['--verify', '--deep', '--strict', appDir])
  console.log(`✓ Built ${appDir} (v${version}${commitSha ? ` · ${commitSha}` : ''})`)

  if (flags.zip) {
    const arch = process.arch === 'arm64' ? 'arm64' : 'x64'
    const zipPath = join(outRoot, `CreoInspector-macos-${arch}.zip`)
    rmSync(zipPath, { force: true })
    runChecked('/usr/bin/ditto', ['-c', '-k', '--sequesterRsrc', '--keepParent', appDir, zipPath])
    console.log(`✓ Packaged standalone archive: ${zipPath}`)
  }

  if (flags.install) {
    const targetParent = flags.installDir ?? resolveDefaultInstallDir()
    mkdirSync(targetParent, { recursive: true })
    const destApp = join(targetParent, INSPECTOR_BUNDLE_DIR_NAME)
    const stagingApp = join(targetParent, `.CreoInspector-staging-${process.pid}.app`)

    rmSync(stagingApp, { recursive: true, force: true })
    runChecked('/usr/bin/ditto', [appDir, stagingApp])
    rmSync(destApp, { recursive: true, force: true })
    runChecked('/bin/mv', [stagingApp, destApp])

    const now = new Date()
    utimesSync(destApp, now, now)

    const lsregister =
      '/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister'
    if (existsSync(lsregister)) {
      spawnSync(lsregister, ['-f', destApp], { stdio: 'ignore' })
    }
    console.log(`✓ Installed ${destApp} (ready in Spotlight / Alfred / Raycast)`)
  }
}

if (import.meta.main) {
  main()
}
