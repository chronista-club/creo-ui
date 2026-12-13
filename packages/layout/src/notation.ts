import type { Structure } from './types'

const ID_RE = /^[^\s|/~]+$/

export interface ParsedNotation {
  readonly structure: Structure
  /** Floating pane IDs (`~` section); weights live in `Layout.attention`. */
  readonly floats: readonly string[]
}

function validateId(id: string): string {
  if (!ID_RE.test(id)) {
    throw new Error(`layout notation: 不正な pane id "${id}"（空白と | / ~ は使えない）`)
  }
  return id
}

/** Parses `"col1 | col2a/col2b ~ float1 float2"` topology notation; throws on invalid or duplicate IDs. */
export function parseNotation(text: string): ParsedNotation {
  const parts = text.split('~')
  if (parts.length > 2) {
    throw new Error('layout notation: float 区切り ~ は 1 つまで')
  }
  const left = (parts[0] ?? '').trim()
  const right = (parts[1] ?? '').trim()

  const columns =
    left === ''
      ? []
      : left.split('|').map((segment) => {
          const trimmed = segment.trim()
          if (trimmed === '') {
            throw new Error('layout notation: 空の列（| の間に pane が無い）')
          }
          const panes = trimmed.split('/').map((s) => {
            const id = s.trim()
            if (id === '') {
              throw new Error('layout notation: 空の pane（/ の間に id が無い）')
            }
            return validateId(id)
          })
          return { panes }
        })

  const floats = right === '' ? [] : right.split(/\s+/).map(validateId)

  const seen = new Set<string>()
  for (const id of [...columns.flatMap((c) => c.panes), ...floats]) {
    if (seen.has(id)) {
      throw new Error(`layout notation: pane id 重複 "${id}"`)
    }
    seen.add(id)
  }

  return { structure: { columns }, floats }
}

/** Formats structure and floats into canonical notation (`parseNotation(formatNotation(x))` round-trips). */
export function formatNotation(structure: Structure, floats: readonly string[] = []): string {
  const seen = new Set<string>()
  for (const id of [...structure.columns.flatMap((c) => [...c.panes]), ...floats]) {
    validateId(id)
    if (seen.has(id)) {
      throw new Error(`layout notation: pane id 重複 "${id}"`)
    }
    seen.add(id)
  }
  for (const col of structure.columns) {
    if (col.panes.length === 0) {
      throw new Error('layout notation: 空の列は直列化できない')
    }
  }
  const cols = structure.columns.map((col) => col.panes.join('/')).join(' | ')
  if (floats.length === 0) return cols
  const floatPart = `~ ${floats.join(' ')}`
  return cols === '' ? floatPart : `${cols} ${floatPart}`
}
