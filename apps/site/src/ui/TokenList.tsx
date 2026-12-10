import type { JSX } from '@solidjs/web'
import { For } from 'solid-js'

export interface DimensionToken {
  name: string
  cssVar: string
  value: string
  hint?: string
  /** Editor Mode field ID to make this row selectable when Mode is ON. */
  editorField?: string
}

/** Visual scale for `spacing` (bar width) or `radius` (corner preview) tokens. */
export function DimensionScale(props: {
  tokens: readonly DimensionToken[]
  type: 'spacing' | 'radius'
  card?: boolean
}): JSX.Element {
  return (
    <div class="docs-dim-scale">
      <For each={props.tokens}>
        {(t) => (
          <div
            class={props.card ? 'creo-card docs-dim-row' : 'docs-dim-row'}
            data-padding={props.card ? 's' : undefined}
            data-editor-fields={t.editorField}
            data-editor-selectable-id={t.editorField ? t.name : undefined}
          >
            <code class="docs-dim-name">{t.name}</code>
            <div class="cu-row cu-center docs-dim-visual-wrap">
              {props.type === 'spacing' ? (
                <div
                  class="docs-dim-visual docs-dim-visual--spacing"
                  style={{ width: `var(${t.cssVar})` }}
                />
              ) : (
                <div
                  class="docs-dim-visual docs-dim-visual--radius"
                  style={{ 'border-radius': `var(${t.cssVar})` }}
                />
              )}
            </div>
            <code class="docs-dim-value">{t.value}</code>
            {t.hint && <span class="docs-dim-hint">{t.hint}</span>}
          </div>
        )}
      </For>
    </div>
  )
}
