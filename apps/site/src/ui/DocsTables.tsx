export interface PropsRow {
  attr: string
  values: string
  def: string
  meaning: string
}

export interface TokensRow {
  slot: string
  token: string
}

export function PropsTable(props: { rows: readonly PropsRow[] }) {
  return (
    <table class="creo-table" data-size="s">
      <thead class="creo-table-head">
        <tr class="creo-table-row">
          <th class="creo-table-cell" scope="col">
            Attribute
          </th>
          <th class="creo-table-cell" scope="col">
            Values
          </th>
          <th class="creo-table-cell" scope="col">
            Default
          </th>
          <th class="creo-table-cell" scope="col">
            Meaning
          </th>
        </tr>
      </thead>
      <tbody class="creo-table-body">
        {props.rows.map((p) => (
          <tr class="creo-table-row">
            <td class="creo-table-cell">
              <code>{p.attr}</code>
            </td>
            <td class="creo-table-cell">
              <code>{p.values}</code>
            </td>
            <td class="creo-table-cell">
              <code>{p.def}</code>
            </td>
            <td class="creo-table-cell">{p.meaning}</td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}

export function TokensTable(props: { rows: readonly TokensRow[] }) {
  return (
    <table class="creo-table" data-size="s">
      <thead class="creo-table-head">
        <tr class="creo-table-row">
          <th class="creo-table-cell" scope="col">
            Slot
          </th>
          <th class="creo-table-cell" scope="col">
            Token
          </th>
        </tr>
      </thead>
      <tbody class="creo-table-body">
        {props.rows.map((t) => (
          <tr class="creo-table-row">
            <td class="creo-table-cell">{t.slot}</td>
            <td class="creo-table-cell">
              <code>{t.token}</code>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
