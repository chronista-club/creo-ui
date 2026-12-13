import type { Structure } from './types'

/** Returns member pane IDs in column-major order. */
export function memberIds(structure: Structure): string[] {
  return structure.columns.flatMap((col) => [...col.panes])
}

export function isMember(structure: Structure, id: string): boolean {
  return structure.columns.some((col) => col.panes.includes(id))
}

/** Removes `id` and drops empty columns; returns `structure` unchanged if absent. */
export function removePane(structure: Structure, id: string): Structure {
  if (!isMember(structure, id)) return structure
  const columns = structure.columns
    .map((col) => ({ panes: col.panes.filter((p) => p !== id) }))
    .filter((col) => col.panes.length > 0)
  return { columns }
}

export function appendColumn(structure: Structure, id: string): Structure {
  return { columns: [...structure.columns, { panes: [id] }] }
}

/** Appends `id` to `columnIndex`, or appends a new column if out of range. */
export function insertIntoColumn(structure: Structure, id: string, columnIndex: number): Structure {
  if (columnIndex < 0 || columnIndex >= structure.columns.length) {
    return appendColumn(structure, id)
  }
  const columns = structure.columns.map((col, i) =>
    i === columnIndex ? { panes: [...col.panes, id] } : col,
  )
  return { columns }
}
