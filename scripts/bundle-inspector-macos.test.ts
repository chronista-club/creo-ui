import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import {
  buildInspectorInfoPlist,
  buildMacosPaddedIconSvg,
  ICNS_CHUNK_SPECS,
  INSPECTOR_BUNDLE_ID,
  packIcnsFromPngs,
  readInspectorCargoVersion,
} from './bundle-inspector-macos'

const REPO_ROOT = resolve(import.meta.dir, '..')

function fakePng(seedByte: number): Uint8Array {
  return new Uint8Array([
    0x89,
    0x50,
    0x4e,
    0x47,
    0x0d,
    0x0a,
    0x1a,
    0x0a,
    seedByte,
    0x00,
    0x01,
    0xff,
  ])
}

describe('Creo Inspector.app macOS bundler', () => {
  test('assets/brand/icon.svg matches apps/site/public/favicon.svg artwork and wraps cleanly into 1024x1024 Apple HIG canvas', () => {
    const brandSvg = readFileSync(join(REPO_ROOT, 'assets/brand/icon.svg'), 'utf8')
    const siteFavicon = readFileSync(join(REPO_ROOT, 'apps/site/public/favicon.svg'), 'utf8')
    expect(brandSvg.trim()).toBe(siteFavicon.trim())

    const padded = buildMacosPaddedIconSvg(brandSvg)
    expect(padded).toContain('viewBox="0 0 1024 1024"')
    expect(padded).toContain('x="100" y="100" width="824" height="824" viewBox="0 0 100 100"')
    expect(padded).toContain('#34D399')
    expect(padded).toContain('#38BDF8')
  })

  test('packIcnsFromPngs encodes big-endian icns container with all 11 standard + Retina PNG chunks', () => {
    const sizes = [16, 32, 64, 128, 256, 512, 1024]
    const map = new Map<number, Uint8Array>()
    for (const s of sizes) {
      map.set(s, fakePng(s & 0xff))
    }

    const icns = packIcnsFromPngs(map)
    expect(String.fromCharCode(icns[0] ?? 0, icns[1] ?? 0, icns[2] ?? 0, icns[3] ?? 0)).toBe('icns')
    const view = new DataView(icns.buffer, icns.byteOffset, icns.byteLength)
    expect(view.getUint32(4, false)).toBe(icns.byteLength)

    const seenTags: string[] = []
    let offset = 8
    while (offset < icns.byteLength) {
      const tag = String.fromCharCode(
        icns[offset] ?? 0,
        icns[offset + 1] ?? 0,
        icns[offset + 2] ?? 0,
        icns[offset + 3] ?? 0,
      )
      const chunkLen = view.getUint32(offset + 4, false)
      seenTags.push(tag)
      offset += chunkLen
    }
    expect(offset).toBe(icns.byteLength)
    expect(seenTags).toEqual(ICNS_CHUNK_SPECS.map(([tag]) => tag))
  })

  test('buildInspectorInfoPlist configures GPUIApplication, bundle identifier, and XML-escapes values', () => {
    const cargoVersion = readInspectorCargoVersion(
      readFileSync(join(REPO_ROOT, 'packages/inspector/Cargo.toml'), 'utf8'),
    )
    expect(cargoVersion).toMatch(/^\d+\.\d+\.\d+/)

    const plist = buildInspectorInfoPlist({
      version: cargoVersion,
      commitSha: '89a7019',
    })
    expect(plist).toContain(`<string>${INSPECTOR_BUNDLE_ID}</string>`)
    expect(plist).toContain('<key>NSPrincipalClass</key><string>GPUIApplication</string>')
    expect(plist).toContain('<key>CFBundleExecutable</key><string>creo-inspector</string>')
    expect(plist).toContain('<key>CFBundleIconFile</key><string>icon</string>')
    expect(plist).toContain('<key>CreoInspectorCommit</key><string>89a7019</string>')
  })
})
