import type { JSX } from '@solidjs/web'
import { For } from 'solid-js'
import CodeBlock from '../../ui/CodeBlock'
import { A } from '../../ui/RouterLink'

const DECISIONS = [
  {
    id: 'D-1',
    topic: 'Editor の粒度',
    decision: 'Mode (universal state) — instance 命名は使わない',
  },
  {
    id: 'D-2',
    topic: '4 方向 semantic layout',
    decision: 'TOP (global) / LEFT (source・過去) / RIGHT (tool・未来) / BOTTOM (utility)',
  },
  {
    id: 'D-3',
    topic: '2 軸の意味',
    decision: '水平=時系列 (左→右: 過去→未来) / 垂直=階層 (上=グローバル, 下=ローカル)',
  },
  {
    id: 'D-4',
    topic: 'Field 宣言',
    decision: 'id / label / type / semantic / group / bind / persistence / role / order?',
  },
  {
    id: 'D-5',
    topic: 'Field source',
    decision: 'あらかじめ (framework) + カスタム (app-specific) の 2 ルート',
  },
  {
    id: 'D-6',
    topic: '非侵襲性',
    decision: 'Editor Layer は Content の座標・可視性・操作を奪わない',
  },
  {
    id: 'D-7',
    topic: 'Mode toggle',
    decision:
      '手動のみ (keyboard / app toggle / programmatic API / Editor Link・MCP)、 自動 ON なし',
  },
  { id: 'D-8', topic: 'Mode OFF の挙動', decision: 'Editor Layer 完全不可視、 field 値は保持' },
  {
    id: 'D-9',
    topic: 'Reactive 反映',
    decision: 'field 変更が bind 先 (token / state / prop) に即反映、 Content が再描画',
  },
  {
    id: 'D-10',
    topic: 'AI agent access',
    decision: '同 protocol を MCP 経由で (enter/select/set/subscribe/exit)',
  },
  {
    id: 'D-11',
    topic: 'Protocol owner',
    decision: 'creo-ui (schema + TS 型 + JSON schema)、 実装は consumer 側',
  },
  {
    id: 'D-12',
    topic: '段階',
    decision:
      'Phase 1 = 設計 memo + tokens / Phase 2 = Web 実装 + MCP / Phase 3+ = Swift / theme 切替',
  },
] as const

export default function EditorMode() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Concepts</p>
        <h1>Editor Mode protocol</h1>
        <p class="docs-page-lead">
          Creo ecosystem の任意の app において、mutable な field を「選んで live
          編集」できるユニバーサルな UI 状態です。Studio / DevEditor 等の instance ではなく、全 app
          が持つ <strong>mode (状態)</strong> です。schema は creo-ui が owner となり、runtime
          実装は consumer 側が担います (<code>@chronista-club/creo-ui-editor-host</code> for
          Web、将来 Swift / Rust)。
        </p>
      </header>

      <section>
        <h2 class="docs-section-title">何を解決するか</h2>
        <p class="docs-page-helper">
          多くの app は「設定画面」や「dev tools」を別 page
          として持ちます。これには次のような課題があります:
        </p>
        <ul class="docs-bullet-list">
          <li>
            page 切替の cognitive break — 実装中の content
            から離れて設定画面に行き、戻る手間が発生します
          </li>
          <li>app ごとに異なる UX — 同じ意味の設定なのに app A と B で UI が違います</li>
          <li>AI agent 不在 — 人間の hand-driven UI のため agent が field を触れません</li>
        </ul>
        <p class="docs-page-helper">
          Editor Mode はこれを <strong>universal overlay protocol</strong> として解決します:
        </p>
        <ul class="docs-bullet-list">
          <li>
            Content layer の上に <strong>4 方向 overlay</strong> として展開します — 別 page
            に移動しません
          </li>
          <li>
            field 宣言と layout を <strong>schema として規定</strong>します — 全 app
            で同じ操作感になります
          </li>
          <li>同 protocol を MCP で expose します — AI agent も同じく field を操作できます</li>
        </ul>
      </section>

      <Decision number="D-1" title="Editor の粒度 — Mode であって Instance ではない">
        <h3>Why</h3>
        <p>
          「Studio」「DevEditor」等の <strong>instance 命名</strong> は app ごとに分裂を招きます。
          Studio の Editor と DevEditor の Editor が「似ているけど違う」と分岐すると、
          共通体験が崩壊します。また AI agent 視点でも instance ごとに違う protocol
          を学習する負債が出ます。
        </p>
        <h3>How it shows up</h3>
        <p>
          creo-ui は <code>EditorMode</code> の 1 概念のみを規定します。各 app は「Editor Mode
          を持つ」と表現するだけで、UI / protocol / MCP API は共通になります。instance 名 (Studio
          など) を Editor の修飾子に使うことは禁止しています。
        </p>
      </Decision>

      <Decision number="D-6" title="非侵襲性 — Content を一切触らない">
        <h3>Why</h3>
        <p>
          Editor Layer が Content の座標を変えると「Editor ON にしたら layout
          が崩れた」という最悪の体験になります。dev tools が「触ると壊れる」場所になり、開発者 /
          designer が Editor Mode を恐れるようになります。結果として機能が使われなくなります。
        </p>
        <h3>How it shows up</h3>
        <p>
          Editor Layer は <strong>position: fixed の overlay のみ</strong> で構成します。Content
          Layer の DOM / z-index / scroll を一切変更しません。ON / OFF を切替えても Content の
          reflow はゼロです。詳しくは <A href="/concepts/layers">Layers</A> を参照してください。
        </p>
      </Decision>

      <Decision number="D-7" title="Mode toggle — 手動のみ、自動 ON なし">
        <h3>Why</h3>
        <p>
          自動 ON (例: dev 環境で常時 ON) は「いつのまにか UI
          が変わっている」という驚きを生みます。AI agent の操作で勝手に ON
          になるのも危険で、編集しているつもりの無い user の content
          を意図せず変えてしまう事故が起きます。
        </p>
        <h3>How it shows up</h3>
        <p>
          ON 経路は明示的な操作のみです: keyboard shortcut (<code>Ctrl+Shift+E</code>)、app 側の
          toggle UI（docs site では <code>&lt;EditorModeToggle /&gt;</code>）、programmatic{' '}
          <code>host.enable()</code>（Console REPL の <code>window.creoEditor.mode.enable()</code>{' '}
          とは異なり <code>EditorHost</code> 本体は直下の <code>host.enable()</code> を呼びます）、
          外部 <code>creo-inspector</code> / MCP (<code>host.mcp.enable()</code>)。dev / production
          の区別はなく、user の意思のみで切替えます。
        </p>
      </Decision>

      <Decision number="D-11" title="Protocol owner — creo-ui が schema、 consumer が runtime">
        <h3>Why</h3>
        <p>
          Schema (field 宣言、layout 規約、MCP API) を creo-ui が独占的に決めることで、platform
          横断の一貫性を担保します。runtime 実装は platform に最適化したい (Web は SolidJS、Swift は
          SwiftUI、Rust は ratatui) ため、consumer 側が持ちます。
        </p>
        <h3>How it shows up</h3>
        <p>
          creo-ui repo は <code>tokens/editor-mode/</code> + <code>docs/design/editor-mode.md</code>{' '}
          を管理します。Web runtime は <code>packages/editor-host/</code>{' '}
          (@chronista-club/creo-ui-editor-host npm) として提供し、Swift / Rust runtime は将来別
          package として展開します。
        </p>
      </Decision>

      <section>
        <h2 class="docs-section-title">All decisions (D-1 〜 D-12)</h2>
        <div class="docs-table-scroll">
          <table class="creo-table" data-size="s">
            <thead class="creo-table-head">
              <tr class="creo-table-row">
                <th class="creo-table-cell" scope="col">
                  #
                </th>
                <th class="creo-table-cell" scope="col">
                  Topic
                </th>
                <th class="creo-table-cell" scope="col">
                  Decision
                </th>
              </tr>
            </thead>
            <tbody class="creo-table-body">
              <For each={DECISIONS}>
                {(d) => (
                  <tr class="creo-table-row">
                    <td class="creo-table-cell">
                      <code>{d.id}</code>
                    </td>
                    <td class="creo-table-cell">{d.topic}</td>
                    <td class="creo-table-cell">{d.decision}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </section>

      <section>
        <h2 class="docs-section-title">
          実装 — @chronista-club/creo-ui-editor-host (Web reference)
        </h2>
        <p class="docs-page-helper">
          SolidJS で書かれた Web reference runtime です。<code>EditorHostProvider</code> + Headless
          な選択・ホバー枠を描く <code>EditorLayer</code> + <code>bind()</code> + Console REPL (
          <code>window.creoEditor</code>) + Auto-discover + URL share + Cross-tab sync + 外部調整 UI
          （<code>creo-inspector</code> 等）と繋ぐ <code>Editor Link</code> を提供しています。
          <A href="/lab/editor">Playground</A> で実演しています。
        </p>
        <CodeBlock
          code={`import { EditorHostProvider, EditorLayer, bind, number, cssVarNumberTarget } from '@chronista-club/creo-ui-editor-host'

// bind({ target, control, placement }) — Provider の下で呼ぶ
bind({
  target: cssVarNumberTarget('card.padding', '--app-card-padding', 18, 'px'),
  control: number({ min: 0, max: 48, step: 1, unit: 'px', variant: 'slider' }),
  placement: { semantic: 'tool', group: 'card', label: 'Card padding', order: 1 },
})

<EditorHostProvider config={{ exposeConsole: true }}>
  <App />
  <EditorLayer />
</EditorHostProvider>

// 対象は app 固有の var (--app-*) にする。 design token を直接 bind すると
// field 登録時に initial が document root へ焼き込まれ、全体に効いてしまう。`}
        />
      </section>
    </>
  )
}

interface DecisionProps {
  number: string
  title: string
  children: JSX.Element
}

function Decision(props: DecisionProps) {
  return (
    <section class="docs-principle">
      <header class="docs-principle-head">
        <span class="docs-principle-number" aria-hidden="true">
          {props.number}
        </span>
        <h2 class="docs-principle-title">{props.title}</h2>
      </header>
      <div class="docs-principle-body">{props.children}</div>
    </section>
  )
}
