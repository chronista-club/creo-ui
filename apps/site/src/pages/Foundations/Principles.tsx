import type { JSX } from '@solidjs/web'
import { For } from 'solid-js'
import {
  ConcentricDiagram,
  FiveTierDiagram,
  GovernanceDiagram,
  LivingDocsDiagram,
  NoHardcodeDiagram,
  ParityDiagram,
  SpacingMarginDiagram,
  TokenAliasDiagram,
} from '../../ui/PrincipleDiagrams'
import { A } from '../../ui/RouterLink'
import { MARGIN_VAL, RADIUS_PX, RADIUS_VAL, SPACING_PX, SPACING_VAL } from '../../ui/token-values'

const QUICK_CHECKS = [
  {
    question: '「2xl の余白トークンを足したい」',
    principle: '原則 01',
    answer: `5 段階（xs〜xl）を超えるため追加しません。広い区切りが必要なら margin.l（${MARGIN_VAL.l}）や margin.xl（${MARGIN_VAL.xl}）を使います。`,
  },
  {
    question: '「spacing と margin を 1 系統にまとめたい」',
    principle: '原則 02',
    answer:
      '要素同士のまとまり（密）とセクション間の呼吸（疎）は役割が異なるため統合しません。用途に応じて layout.gap.* エイリアスを選びます。',
  },
  {
    question: '「カードの中のボタンの角丸が浮いて見える」',
    principle: '原則 04',
    answer:
      '親子に同じ角丸を指定せず、「子の角丸 = 親の角丸 − 親の padding」（concentric() ヘルパー）で同心円に揃えます。',
  },
  {
    question: '「CSS に直接 16px や #3fb984 を書いてよい？」',
    principle: '原則 06',
    answer:
      '固定値の直書きはテーマ切替・Editor Mode・他環境との同期を壊すため禁止です。必ず var(--spacing-*) や var(--color-*) を参照します。',
  },
  {
    question: '「先にドキュメントへ未実装の API を書いてよい？」',
    principle: '原則 07',
    answer:
      '利用者が存在しない API を呼ぶ原因になるため不可です。トークン・実装・ドキュメントは同じ PR で揃えます。',
  },
] as const

export default function Principles() {
  return (
    <>
      <header class="docs-page-header">
        <p class="docs-page-eyebrow">Foundations</p>
        <h1>Principles</h1>
        <p class="docs-page-lead">
          <code>creo-ui</code> のトークン設計とデザインシステム運用を貫く{' '}
          <strong>8 つの原則</strong>{' '}
          です。「なぜこの構造になっているのか」を明確にし、トークンの追加・整理、コンポーネント実装、ドキュメント更新で迷ったときの共通の判断基準として使います。
        </p>
      </header>

      <Principle
        number="01"
        title="5 段階のサイズ体系（xs / s / m / l / xl）"
        rule="寸法スケールは xs / s / m / l / xl の 5 段階を基本骨格とします。中央の m を標準（既定値）とし、上下に 2 段階ずつ配置します。"
        diagram={<FiveTierDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          人が一度に無理なく見分けられる選択肢は <strong>5〜9 個前後</strong> です。5
          段階に絞ることで全体像を一目で把握でき、「8px と 10px と 12px
          のどれを使うべきか」といった迷いや実装ごとのバラつきを防げます。適度な制約があることで、誰が組んでもリズムの揃った画面になります。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          <code>spacing</code>・<code>margin</code>・<code>radius</code>・<code>shadow</code>・
          <code>typography.size</code>・<code>typography.display</code>・
          <code>typography.icon</code>・<code>layout.container</code>・
          <code>layout.grid.col-min</code> のすべてが <code>xs / s / m / l / xl</code>{' '}
          で統一されています（<code>sm / md / lg</code> のような別表記は使いません）。
        </p>
        <p>
          ボタンや入力欄などのコンポーネントの <code>size</code> 属性は、この中央 3 段階（
          <code>s / m / l</code>）を抜粋します。例外として角丸の <code>none</code>（0px）/
          <code>full</code>（ピル形状）や影の <code>none</code> だけを両端の特殊値として持ちます。
        </p>
      </Principle>

      <Principle
        number="02"
        title="Spacing と Margin の分離 — 要素のまとまりとセクションの呼吸"
        rule={`spacing.* は要素同士の隙間（密なまとまり）、margin.* はブロック外側の余白（疎な区切り）です。中央の m = ${SPACING_VAL.m} で一致し、l / xl で大きく開く 2 系統に分かれています。`}
        diagram={<SpacingMarginDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          文章における「段落内の行間」と「段落同士の間隔」の関係を UI
          レイアウトに広げた設計です。同じカード内の要素を束ねる余白と、話題が切り替わるセクション間の余白とでは求められる広さが質的に異なります。1
          本のスケールで兼用すると、「カード内の余白とセクション間の余白が同じで境界が分かりにくい」といった違和感が生じます。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          どちらも中央の <code>{`m = ${SPACING_VAL.m}`}</code> で結節し、大きいサイズ（
          <code>l</code> / <code>xl</code>）になるほど <code>margin</code>{' '}
          が大きく呼吸をとります。たとえばフォーム項目の縦並びには{' '}
          <code>{`spacing.s (${SPACING_VAL.s})`}</code> や{' '}
          <code>{`spacing.m (${SPACING_VAL.m})`}</code> を、ヒーロー領域と次セクションの区切りには{' '}
          <code>{`margin.l (${MARGIN_VAL.l})`}</code> や{' '}
          <code>{`margin.xl (${MARGIN_VAL.xl})`}</code> を使います。詳細は{' '}
          <A href="/foundations/spacing">Spacing &amp; Margin</A> を参照してください。
        </p>
      </Principle>

      <Principle
        number="03"
        title="基本トークンと意味エイリアスの二層構造"
        rule="第 1 層の基本トークン（spacing / margin / radius / shadow）は実数値を持ち、第 2 層の意味エイリアス（layout.gap.* など）は用途名で基本トークンを参照します。"
        diagram={<TokenAliasDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          画面を組むときは「ここは隣り合う要素の間隔（<code>sibling</code>
          ）」「ここはセクションの区切り（
          <code>section</code>）」のように <strong>役割（意図）</strong>{' '}
          で考えるのが自然です。一方、システム全体の密度やトーンを調整するときは基本トークンの実数値を変えるだけで全箇所が一斉に追従する必要があります。実数値と用途名を二層に分けることで、意図の分かりやすさと保守性を両立します。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          DTCG の参照記法（<code>{'{spacing.m}'}</code> など）を Style Dictionary v5
          がビルド時に解決します。アプリケーション側は意味エイリアス（
          <code>--layout-gap-sibling</code> や <code>--layout-gap-section</code>）を優先して使い、
          <code>creo-ui</code> 側は基本トークンで全体のバランスを整えます。
        </p>
      </Principle>

      <Principle
        number="04"
        title="同心円の角丸（Concentric Corners）"
        rule="入れ子になる親子の角丸は「子の角丸 = 親の角丸 − 親の padding」で揃えます。Web では concentric() ヘルパーで自動計算できます。"
        diagram={<ConcentricDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          外側のカードと内側の要素の角丸が同じ中心点（同心円）を共有していると、角のカーブに沿って余白の幅が均一になり、自然で落ち着いた見た目になります。逆に親子へ同じ角丸値を指定すると中心がズレ、角の内側だけが詰まったり浮いたりして窮屈な印象になります（Apple
          HIG でも標準化された原則です）。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          たとえば親カードの角丸が <code>{`radius.xl (${RADIUS_VAL.xl})`}</code>、内側余白が{' '}
          <code>{`spacing.m (${SPACING_VAL.m})`}</code> のとき、内側の要素は{' '}
          <code>{`${RADIUS_VAL.xl} − ${SPACING_VAL.m} = ${RADIUS_PX.xl - SPACING_PX.m}px`}</code>（
          <code>radius.m</code> 相当）で綺麗に揃います。CSS では{' '}
          <code>@chronista-club/creo-ui-editor-host</code> の{' '}
          <code>concentric('var(--radius-xl)', 'var(--spacing-m)')</code> を使うと{' '}
          <code>calc()</code>{' '}
          式が生成され、後から親の値を変更しても子の角丸が自動で追従します。詳細は{' '}
          <A href="/foundations/concentric-corner">Concentric corner</A> を参照してください。
        </p>
      </Principle>

      <Principle
        number="05"
        title="マルチプラットフォームの一貫性 — 意味の統一と命名の現地化"
        rule="単一のトークン・テーマ正本から Web（CSS）・Apple（SwiftUI）・Rust（GPUI / 構造体定数）を生成します。意味と値は完全に揃え、命名規則は各言語の標準慣習に従います。"
        diagram={<ParityDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          Creo エコシステムでは Web アプリだけでなく、Rust / GPUI 製のネイティブツール（
          <code>creo-inspector</code> など）や SwiftUI
          製アプリが同じデザイン言語を共有します。環境ごとに別管理すると「Web
          とネイティブアプリでブランド色や余白が微妙に違う」というズレが必ず起きるため、上流の正本を
          1 つに絞っています。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          5 色パレット定義の <code>{'protocol/themes/*.kdl'}</code>、定数トークンの{' '}
          <code>{'tokens/**/*.json'}</code>、共有アイコンの <code>icons/</code> を正本とし、
          <code>bun run build</code>（Style Dictionary v5 + 専用ジェネレータ）で Web の{' '}
          <code>--color-brand-primary</code>、Swift の <code>.colorBrandPrimary</code>、Rust の{' '}
          <code>COLOR_BRAND_PRIMARY</code> を一括出力します。パイプラインの詳細は{' '}
          <A href="/concepts/multi-platform">Multi-platform</A> を参照してください。
        </p>
      </Principle>

      <Principle
        number="06"
        title="ハードコード禁止 — すべてトークン経由で参照する"
        rule="コンポーネントや画面スタイルに色コード（#...）や生のピクセル値（16px など）を直接書くことは禁止です。必ず CSS 変数や生成定数を経由します。"
        diagram={<NoHardcodeDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          固定値を 1 箇所でも直書きすると、<strong>12 テーマの切り替え</strong>・
          <strong>Editor Mode でのライブ編集</strong>・
          <strong>Web / Swift / Rust 間の見た目同期</strong> の 3
          つがその箇所だけ同時に効かなくなります。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          <code>@chronista-club/creo-ui/components.css</code>{' '}
          の全コンポーネントはもちろん、このドキュメントサイト自身もすべてトークン経由で組まれています。そのためトークン値を更新するとサイト全体の見た目に即座に反映され、設定漏れや退行を目視と自動検査の両方で検知できる仕組みになっています。
        </p>
      </Principle>

      <Principle
        number="07"
        title="Living Documentation — 仕様・実装・ドキュメントの 3 点同期"
        rule="トークン正本（protocol/・tokens/）、パッケージ実装（packages/）、ドキュメント（apps/site・docs/）の 3 つは常に同じ PR で同期させ、実態との乖離を残しません。"
        diagram={<LivingDocsDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          実装より先にドキュメントだけが先行したり、逆にトークン名を変えたのに README
          やサイトが古いまま残ったりすると、利用者や AI
          エージェントが存在しないクラス名・変数名を書いてしまいます。公開ドキュメントは常に「いま動く実装の正確な鏡」である必要があります。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          変更時は同じ PR の中で生成物（Swift / Rust トークン）と解説ページを更新し、
          <code>bun run check:drift</code>（サイト内の CSS クラス・カスタムプロパティ・
          <code>data-*</code> 属性の実在照合）と <code>bun run health</code>{' '}
          をパスしてからマージします。もし実装とドキュメントの食い違いを見つけた場合は、新機能追加よりも食い違いの解消を最優先します。
        </p>
      </Principle>

      <Principle
        number="08"
        title="2 軸の設計ガバナンス — 構想主導と現場フィードバック駆動"
        rule="新しい概念や基盤構造は creo-ui 側から主導して提案し、日々の API の使い勝手や部品の拡充は利用アプリ側の実運用フィードバックを起点に育てます。"
        diagram={<GovernanceDiagram />}
      >
        <h3>なぜそうするのか</h3>
        <p>
          利用アプリ側の要望待ちだけにすると、5 段階スケールや 5 色 Theme Protocol、3D Frame、Editor
          Mode のような「まだ語彙自体が存在しない新しい仕組み」はいつまでも生まれません。反対に{' '}
          <code>creo-ui</code>{' '}
          側の理想だけで先回りしすぎると、現場で使われない複雑な仕様や不要な改名を繰り返してしまいます。
        </p>
        <h3>実際の現れ方</h3>
        <p>
          迷ったときは <strong>「利用側がいまの語彙で要求を具体的に表現できるか」</strong>{' '}
          を基準にします。表現できない領域は <code>creo-ui</code>{' '}
          が先にコンセプトとプロトタイプを起こし、表現できる領域（属性の過不足、移行時のつまずき、アクセシビリティ改善など）は実際の利用フィードバックを受けてから的確に反映します。
        </p>
      </Principle>

      <section class="docs-principles-footnote">
        <h2 class="docs-section-title">迷ったときの判断クイックリファレンス</h2>
        <div class="docs-pdiag-qref">
          <For each={QUICK_CHECKS}>
            {(item) => (
              <div class="docs-pdiag-qref-card">
                <div class="docs-pdiag-qref-top">
                  <strong>{item.question}</strong>
                  <span class="docs-pdiag-badge">{item.principle}</span>
                </div>
                <p>{item.answer}</p>
              </div>
            )}
          </For>
        </div>
      </section>
    </>
  )
}

interface PrincipleProps {
  number: string
  title: string
  rule: string
  diagram?: JSX.Element
  children: JSX.Element
}

function Principle(props: PrincipleProps) {
  return (
    <section class="docs-principle">
      <header class="docs-principle-head">
        <span class="docs-principle-number" aria-hidden="true">
          {props.number}
        </span>
        <h2 class="docs-principle-title">{props.title}</h2>
      </header>
      <p class="docs-principle-rule">{props.rule}</p>
      {props.diagram}
      <div class="docs-principle-body">{props.children}</div>
    </section>
  )
}
