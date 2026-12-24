import { createSignal, For } from 'solid-js'
import { A } from './RouterLink'

type LayerId = 'targets' | 'compiler' | 'ssot'

interface LayerSpec {
  id: LayerId
  step: string
  title: string
  summary: string
  links: readonly { label: string; code: string; href: string }[]
}

const LAYERS: readonly LayerSpec[] = [
  {
    id: 'targets',
    step: 'Layer 3 · Platforms',
    title: '各プラットフォームの実装パッケージ',
    summary: '生成された定数・テーマ・アイコンを受け取り、各環境の UI 部品と Shell を提供します。',
    links: [
      {
        label: 'Web (SolidJS 2 + CSS)',
        code: 'creo-ui · icons · layout · frame · rhythm · character',
        href: '/getting-started',
      },
      { label: 'Apple (SwiftUI)', code: 'CreoUI (SPM)', href: '/packages/native' },
      {
        label: 'Rust & GPUI 0.3',
        code: 'creo-ui · creo-ui-gpui · creo-inspector',
        href: '/packages/native',
      },
    ],
  },
  {
    id: 'compiler',
    step: 'Layer 2 · Pipeline',
    title: '変換・コード生成レイヤー（bun run build）',
    summary:
      'KDL パレットの 53 スロット展開、Style Dictionary v5 変換、アイコン辞書抽出を一括実行します。',
    links: [
      {
        label: 'Multi-platform pipeline',
        code: 'transforms/* · scripts/build-icons.ts',
        href: '/concepts/multi-platform',
      },
    ],
  },
  {
    id: 'ssot',
    step: 'Layer 1 · Single Source of Truth',
    title: '単一ソース層（KDL · DTCG · SVG）',
    summary: 'すべての色・尺度・拍動・共有アイコンの唯一の正本です。手編集はここだけに行います。',
    links: [
      {
        label: 'Theme Protocol (12 themes)',
        code: 'protocol/themes/*.kdl',
        href: '/foundations/theming',
      },
      {
        label: 'Design Tokens (5-tier)',
        code: 'tokens/**/*.json',
        href: '/foundations/principles',
      },
      { label: 'Shared Icons (70 + 173)', code: 'icons/*.svg', href: '/icons' },
    ],
  },
]

/**
 * creo-ui の 3 層アーキテクチャ（SSOT 基盤 → 変換パイプライン → 3 プラットフォーム）を
 * アイソメトリック 3D レイヤーと連動インスペクタで表現するダイアグラム。
 */
export default function ArchitectureDiagram() {
  const [active, setActive] = createSignal<LayerId | null>(null)

  const stateOf = (id: LayerId) => {
    const cur = active()
    if (!cur) return 'idle'
    return cur === id ? 'focus' : 'dim'
  }

  return (
    <div class="docs-arch3d" onPointerLeave={() => setActive(null)}>
      {/* 左: 3D アイソメトリック積層ステージ */}
      <div class="docs-arch3d-stage" aria-hidden="true">
        <div class="docs-arch3d-glow" />
        <div class="docs-arch3d-scene">
          {/* Top Plane: 3 Platforms */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--top"
            data-state={stateOf('targets')}
            onPointerEnter={() => setActive('targets')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill">L3</span>
              <span>PLATFORMS</span>
            </div>
            <div class="docs-arch3d-tiles">
              <div class="docs-arch3d-tile">
                <strong>Web</strong>
                <span>Solid 2 · CSS</span>
              </div>
              <div class="docs-arch3d-tile">
                <strong>Apple</strong>
                <span>SwiftUI</span>
              </div>
              <div class="docs-arch3d-tile">
                <strong>Rust</strong>
                <span>Tokens · GPUI</span>
              </div>
            </div>
          </div>

          {/* Projection beam L2 -> L3 */}
          <div class="docs-arch3d-beam docs-arch3d-beam--upper" />

          {/* Middle Plane: Compiler */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--mid"
            data-state={stateOf('compiler')}
            onPointerEnter={() => setActive('compiler')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill">L2</span>
              <span>COMPILER · bun run build</span>
            </div>
            <div class="docs-arch3d-chips">
              <span>Protocol</span>
              <span>Style Dictionary v5</span>
              <span>Icon Builder</span>
            </div>
          </div>

          {/* Projection beam L1 -> L2 */}
          <div class="docs-arch3d-beam docs-arch3d-beam--lower" />

          {/* Bottom Plane: SSOT Foundation */}
          <div
            class="docs-arch3d-slab docs-arch3d-slab--base"
            data-state={stateOf('ssot')}
            onPointerEnter={() => setActive('ssot')}
          >
            <div class="docs-arch3d-slab-head">
              <span class="docs-arch3d-pill is-ssot">L1 · SSOT</span>
              <span>SINGLE SOURCE OF TRUTH</span>
            </div>
            <div class="docs-arch3d-tiles">
              <div class="docs-arch3d-tile is-ssot">
                <strong>KDL</strong>
                <span>12 Themes</span>
              </div>
              <div class="docs-arch3d-tile is-ssot">
                <strong>DTCG</strong>
                <span>5-Tier Tokens</span>
              </div>
              <div class="docs-arch3d-tile is-ssot">
                <strong>SVG</strong>
                <span>70 + 173 Icons</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* 右: 3D レイヤーと双方向連動する読みやすい説明リスト */}
      <div class="docs-arch3d-legend">
        <For each={LAYERS}>
          {(layer) => (
            <div
              class="docs-arch3d-card"
              data-state={stateOf(layer.id)}
              onPointerEnter={() => setActive(layer.id)}
              onFocusIn={() => setActive(layer.id)}
            >
              <div class="docs-arch3d-card-step">{layer.step}</div>
              <h3 class="docs-arch3d-card-title">{layer.title}</h3>
              <p class="docs-arch3d-card-body">{layer.summary}</p>
              <div class="docs-arch3d-links">
                <For each={layer.links}>
                  {(lnk) => (
                    <A href={lnk.href} class="docs-arch3d-link">
                      <span class="docs-arch3d-link-label">{lnk.label}</span>
                      <span class="docs-arch3d-link-code">{lnk.code}</span>
                    </A>
                  )}
                </For>
              </div>
            </div>
          )}
        </For>
      </div>
    </div>
  )
}
