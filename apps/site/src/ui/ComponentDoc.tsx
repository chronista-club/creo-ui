import type { JSX } from '@solidjs/web'
import { Show } from 'solid-js'
import { type PropsRow, PropsTable, type TokensRow, TokensTable } from './DocsTables'
import EditorModeToggle from './EditorModeToggle'
import { A } from './RouterLink'

export interface ComponentDocProps {
  title: string
  lead: JSX.Element
  /** Editor Mode 操作対象の短い説明（指定時は標準 Live preview ヘルパ文を自動出力） */
  playgroundHint?: JSX.Element
  /** Live preview セクション冒頭のカスタムヘルパ文（playgroundHint より優先） */
  previewHelper?: JSX.Element
  preview: JSX.Element
  props: readonly PropsRow[]
  tokens: readonly TokensRow[]
  /** Token reference と Accessibility の間に差し込む比較・構造セクション */
  beforeAccessibility?: JSX.Element
  accessibility?: readonly JSX.Element[]
  /** Accessibility の直後に差し込む追加セクション */
  afterAccessibility?: JSX.Element
  doList?: readonly JSX.Element[]
  dontList?: readonly JSX.Element[]
  code?: string
  codeTitle?: string
  children?: JSX.Element
}

export function ComponentDoc(p: ComponentDocProps) {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Components</p>
        <h1>{p.title}</h1>
        <p class="docs-page-lead">{p.lead}</p>
      </header>

      <section>
        <h2 class="docs-section-title">Live preview</h2>
        <Show
          when={p.previewHelper}
          fallback={
            <Show when={p.playgroundHint}>
              <p class="docs-page-helper">
                <kbd>Ctrl+Shift+E</kbd> (or <kbd>⌘+Shift+E</kbd>) か下の toggle で Editor Mode ON →
                floating inspector panel から {p.playgroundHint} 「画面から選ぶ」を押してから対象を
                click するとその instance に field が絞られる (
                <A href="/concepts/editor-mode">Editor Mode protocol</A>)。
              </p>
            </Show>
          }
        >
          <p class="docs-page-helper">{p.previewHelper}</p>
        </Show>
        <div class="docs-component-preview">{p.preview}</div>
      </section>

      <section>
        <h2 class="docs-section-title">Props</h2>
        <PropsTable rows={p.props} />
      </section>

      <section>
        <h2 class="docs-section-title">Token reference</h2>
        <TokensTable rows={p.tokens} />
      </section>

      {p.beforeAccessibility}

      <Show when={p.accessibility && p.accessibility.length > 0}>
        <section>
          <h2 class="docs-section-title">Accessibility</h2>
          <ul class="docs-bullet-list">
            {p.accessibility?.map((item) => (
              <li>{item}</li>
            ))}
          </ul>
        </section>
      </Show>

      {p.afterAccessibility}

      <Show when={(p.doList && p.doList.length > 0) || (p.dontList && p.dontList.length > 0)}>
        <section>
          <h2 class="docs-section-title">Do / Don't</h2>
          <div class="docs-do-dont">
            <div class="docs-do">
              <h3>Do</h3>
              <ul class="docs-bullet-list">
                {p.doList?.map((item) => (
                  <li>{item}</li>
                ))}
              </ul>
            </div>
            <div class="docs-dont">
              <h3>Don't</h3>
              <ul class="docs-bullet-list">
                {p.dontList?.map((item) => (
                  <li>{item}</li>
                ))}
              </ul>
            </div>
          </div>
        </section>
      </Show>

      <Show when={p.code}>
        <section>
          <h2 class="docs-section-title">{p.codeTitle ?? 'Code'}</h2>
          <pre class="docs-code">
            <code>{p.code}</code>
          </pre>
        </section>
      </Show>

      {p.children}
    </>
  )
}

export function EditorPlayground(props: {
  label?: string
  stageClass?: string
  children: JSX.Element
}) {
  return (
    <>
      <div class="docs-preview-row-label">{props.label ?? 'Playground (Editor Mode)'}</div>
      <div class={props.stageClass ?? 'cu-row cu-center docs-playground-stage'}>
        {props.children}
      </div>
      <EditorModeToggle />
    </>
  )
}

export function PreviewGroup(props: { label: string; class?: string; children: JSX.Element }) {
  return (
    <>
      <div class="docs-preview-row-label">{props.label}</div>
      <div class={props.class ?? 'cu-row cu-gap-s cu-center docs-preview-grid'}>
        {props.children}
      </div>
    </>
  )
}

export function DocSection(props: {
  title: string
  lead?: JSX.Element
  helper?: JSX.Element
  children?: JSX.Element
}) {
  return (
    <section>
      <h2 class="docs-section-title">{props.title}</h2>
      <Show when={props.lead}>
        <p class="docs-page-lead">{props.lead}</p>
      </Show>
      <Show when={props.helper}>
        <p class="docs-page-helper">{props.helper}</p>
      </Show>
      {props.children}
    </section>
  )
}
