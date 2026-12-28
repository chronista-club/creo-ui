# CreoUI (Swift)

creo-ui Design System tokens for Apple platforms (iOS / macOS / watchOS / tvOS).

単一の W3C Design Tokens (DTCG) から生成された SwiftUI `Color` extension / `CreoUITokens` 定数に加え、12 theme の `CreoTheme` 注入、`.creoText()` typography modifier、および **Principal Layout Shells (`CUEdgeShell` / `CURail`) + 4兄弟共通 3時間視点レンズ (`CUStageLens`)** を Swift Package Manager 経由で提供する。

## 対応 Platform

- iOS 17+
- macOS 14+
- watchOS 10+
- tvOS 17+

Swift tools-version: 5.9

## インストール

現状は **path 依存 (sibling checkout)** で導入します。creo-ui を隣に checkout し、
`Package.swift` の `dependencies` に追加:

```swift
// 例: ~/repos/my-app と ~/repos/creo-ui が並んでいる場合
dependencies: [
    .package(path: "../creo-ui/packages/swift"),
],
targets: [
    .target(
        name: "MyApp",
        dependencies: [
            .product(name: "CreoUI", package: "swift"),
        ]
    ),
]
```

実例: Ladyland (`chronista-club/ladyland`) が `.package(path: "../../creo-ui/packages/swift")` で
導入済み (2026-07-30)。

repo root にも同じ `CreoUI` product を公開する `Package.swift` があります。Git URL は
**この manifest を含む commit の revision 固定**で利用できます（独立 package tag は SPM の
semver tag として扱わない）。既存の `packages/swift` path 依存も維持します。

```swift
.package(url: "https://github.com/chronista-club/creo-ui.git", revision: "<commit-sha>")
// target dependency: .product(name: "CreoUI", package: "creo-ui")
```

## 共通アイコン

```swift
CreoIcon(.search, size: 24).foregroundStyle(.primary)
CreoIcon(.microphone).foregroundStyle(.secondary)
CreoIcon(.stop)
```

`CreoIconName` の意味名・絵柄は `icons/catalog.json` と `icons/svg/` が正本です。
Phosphor の同じベクター素材を Web / Swift / GPUI で共有し、SF Symbols には置き換えません。
SwiftUI の `Path` を生成し、正方形の縦横比を保って中央に描画します。
`CreoIcon` は装飾扱いなので、操作名は親の `Button` に `.accessibilityLabel(...)` で付けます。
`CreoIconShape` は任意サイズの Shape としても使えます。

## 使い方

```swift
import CreoUI
import SwiftUI

struct HeroView: View {
    @Environment(\.creoTheme) private var theme

    var body: some View {
        Text("Creo")
            .creoText(.titleCard)                 // typography role (Dynamic Type 対応)
            .foregroundColor(theme.brandPrimary)  // theme 経由の色
            .padding(CreoUITokens.spacingM)       // CGFloat token
            .background(theme.surfaceBgSubtle)
            .cornerRadius(CreoUITokens.radiusM)
    }
}
```

### Theme 注入 (`@Environment(\.creoTheme)`)

12 theme (6 family × light/dark: `mint` / `sora` / `contrast` / `oldschool` / `tale` / `ichimi`) を `CreoTheme` struct として同梱。
app root で 1 回注入すれば、CreoUI component と `theme.*` 参照の全 view に行き渡る:

```swift
// 固定 theme
ContentView().creoTheme(.soraDark)

// 外観モード追従 — colorScheme を見て light/dark を自動選択
ContentView().creoTheme(.mint)

// 独自 theme (copy-modify) — AV semantic 等の実験にも
var live = CreoTheme.mintDark
live.brandPrimary = Color(red: 1.0, green: 0.2, blue: 0.2)
ContentView().creoTheme(live)
```

- 何も注入しない場合の default は `.mintDark` (= flat 定数と同じ値。既存 consumer の見た目は不変)
- flat 定数 (`Color.colorBrandPrimary` 等) は mint-dark 焼き込みの後方互換 API として残る
- gradient token は CSS 文字列のため `CreoTheme` に含まない (LinearGradient 対応は Phase 3)

### Typography (`.creoText()`)

typography token を「役割」で適用する。`@ScaledMetric` による Dynamic Type scaling と
line-height 換算 (CSS 倍率 → `lineSpacing`) を一元化:

```swift
Text("ページ見出し").creoText(.titlePage)      // 44pt bold tight
Text("本文テキスト").creoText(.body)           // 16pt regular normal
Text("強調テキスト").creoText(.bodyEmphasis)   // 16pt semibold
Text("補足").creoText(.bodyHelper)             // 14pt
```

role は `titleHero / titlePage / titleSection / titleSubsection / titleCard /
bodyLead / body / bodyEmphasis / bodyHelper / bodyCaption` の 10 種
(web 実装の size × weight × line-height の実勢と同じ組)。`CreoTextStyle` は struct
なので copy-modify で独自 style も組める。

### Principal Layout Shells (`CUEdgeShell` / `CURail` / `CUStageLens`)

Web 版 `@chronista-club/creo-ui/shells` ([docs/design/principal-layout.md](../../docs/design/principal-layout.md)) と 1:1 対称の空間骨格プリミティブおよび 4兄弟 (`Ladyland` / `DarkNight` / `FloorBurst` / `lnx`) 共通の 3 時間視点レンズ (`Compose` → `Perform` → `Produce`):

```swift
let leftRails: [CURailDef] = [
    CURailDef(id: "play", systemImage: "pianokeys", labelKey: "leftEdge.rail.play", route: "/play", order: 0),
    CURailDef(
        id: "catalog",
        systemImage: "plus.square.on.square",
        labelKey: "leftEdge.rail.catalog",
        route: "/catalog",
        order: 1,
        peek: { AnyView(CatalogPeekView()) }
    ),
]

CUEdgeShell {
    MainStageView()
} upEdge: {
    CUStageLensPicker(selection: $lens)
} leftEdge: {
    CURail(
        registry: leftRails,
        pathname: leftRoute,
        onNavigate: { leftRoute = $0 },
        region: .leftEdge,
        peekOpen: leftPeekOpen
    )
} rightEdge: {
    CURail(
        registry: rightRails,
        pathname: rightRoute,
        onNavigate: { rightRoute = $0 },
        region: .rightEdge,
        peekWidth: rightPeekWidth,
        resizing: isResizingRight,
        peekOpen: rightPeekOpen
    )
} downEdge: {
    BottomDockView()
}
```

- **位置語彙 SSOT (`PL-2`)**: `CUEdgeRegion` (`leftEdge` / `rightEdge` / `upEdge` / `downEdge`) / `CUCornerRegion` / `CURegion` / `CURailRegion`
- **Route SSOT (`PL-4`)**: `selectRailId(pathname:registry:)` (path-segment 境界の最長 prefix 一致)、`cuRailsByOrder`、`cuRailById`、`CURailState.isExpanded`
- **ホバー即応ピルラベル**: macOS / iPadOS でアイコンにポインタを載せた瞬間（遅延 0 秒）、`center` 側（`leftEdge` は右、`rightEdge` は左）へラベル名の角丸ピルが浮かびます。ピルはクリックを受けないので、隣の peek や `center` の操作を邪魔しません。OS 標準ツールチップ（`.help`）と二重にならないよう、ピルを使う設定（既定）では `.help` を空にしています。従来の OS ツールチップに戻したいときは `CURail(..., showsHoverLabel: false)` を渡してください。判定ロジックは `CURailHoverCallout`（`isVisible` / `expansionEdge` / `gap` / `helpText`）です。`CUEdgeShell` は左右 edge を `center` より手前（`zIndex(10)`）に重ねるので、peek が閉じていてもピルが `center` の下に隠れません
- **3 時間視点レンズ (`CUStageLens`)**: `.compose` / `.perform` (`isPerformanceLocked == true`) / `.produce` + `CUStageLensPicker`

### 横断滑走ピルグループ (`CUPillGroup`)

複数のカプセルレール間を単一の背景ピルが横断滑走し、選択中のみラベル展開（`.activeOnly`）および Rhythm 3 拍（`CreoUITokens.rhythmTempoBpm` 基準）で自然減衰する一時フォーカスカーソル枠を備えたトップバー／スイッチャ部品です。

```swift
CUPillGroup(
    rails: [
        CUPillGroupRail(id: "flow", items: [
            CUPillItem(id: "atlas", title: "Atlas", icon: .globe),
            CUPillItem(id: "memory", title: "Memory", icon: .file),
        ]),
        CUPillGroupRail(id: "views", isSubtle: true, items: [
            CUPillItem(id: "settings", title: "Settings", icon: .gear),
        ]),
    ],
    activeID: activeScene,
    tone: .brand,
    labelDisplay: .activeOnly,
    allowsDeselection: true,
    onSelect: { activeScene = $0 }
)
```

### ピン留めタブバー (`CUPinnableTabBar` / `CUPinnableTabState`)

VS Code やブラウザのプレビュータブと同じ「ピン留めタブ × N ＋ 選択に追従するプレビュー × 1」のタブバーです。
状態は純粋な値型 `CUPinnableTabState` が持ち、`CUPinnableTabBar` は表示だけを担います。

```swift
@State private var tabs = CUPinnableTabState<String>()

// 一覧で選択したら追従プレビュー枠を置き換える
tabs.focus(selectedTrackID)

CUPinnableTabBar(
    items: tabs.orderedIDs.map { id in
        CUPinnableTabItem(id: id, title: title(of: id), subtitle: "Kbd", isPinned: tabs.isPinned(id))
    },
    activeID: tabs.activeID,
    onSelect: { tabs.focus($0) },
    onTogglePin: { tabs.togglePin($0) },
    onClose: { tabs.close($0) },
    leading: { Text("Focus").creoText(.bodyCaption) }
)

// 元データから要素が消えたら孤児タブを掃除する
tabs.prune(keeping: Set(tracks.map(\.id)))
```

- **遷移**: `focus`（未ピンならプレビュー枠を置き換え）/ `pin`（プレビューを昇格）/ `unpin`（表示中ならプレビューへ降格して表示を保つ）/ `togglePin` / `close`（表示中なら右隣、無ければ左隣へ）/ `prune(keeping:)`
- **不変条件**: ピン留めは重複なし、プレビューはピン留めと重複しない、タブがあれば `activeID` は必ずその中のどれか。`Codable` で保存した値が壊れていても読み込み時に正規化します
- **角の規律**: バー外帯は直角（区画）、タブチップは `radiusS` の角丸（クリックできる個体）。未ピンのプレビューは破線枠＋イタリックで区別します
- `leading` / `trailing` はどちらも省略できます（ラベル付きで渡してください）。アニメーションは `rhythm`（既定 `.interaction`）に従い、Reduce Motion では止まります

## 提供するトークン

| Category | 命名 | 型 |
|----------|------|----|
| `color.*` | `Color.colorBrandPrimary`, `Color.colorSemanticError` 等 | `SwiftUI.Color` |
| `spacing.*` | `CreoUITokens.spacingXs` ... `spacingXl` (5 step) | `CGFloat` |
| `margin.*` | `CreoUITokens.marginXs` ... `marginXl` (5 step) | `CGFloat` |
| `radius.*` | `CreoUITokens.radiusNone`, `radiusXs` ... `radiusFull` (5 step + special) | `CGFloat` |
| `typography.size.*` | `CreoUITokens.typographySizeM` 等 (body, 5 step) | `CGFloat` |
| `typography.display.*` | `CreoUITokens.typographyDisplayM` 等 (heading, 5 step) | `CGFloat` |
| `layout.gap.*` | `CreoUITokens.layoutGapSibling` 等 (semantic between-ness) | `CGFloat` |
| `layout.target.*` | `CreoUITokens.layoutTargetTap` (=44) / `Focus` / `Hit` (Apple HIG accessibility) | `CGFloat` |
| `typography.title.*` | `CreoUITokens.typographyTitlePage` 等 (role-based headings) | `CGFloat` |
| `typography.body.*` | `CreoUITokens.typographyBodyDefault` 等 (role-based body) | `CGFloat` |
| `typography.weight.*` | `CreoUITokens.typographyWeightRegular` 等 | `Double` |
| `typography.family.*` / `shadow.*` | `CreoUITokens.typographyFamilySans` 等 | `String` |

全定数は [packages/swift/Sources/CreoUI/Generated/Tokens.swift](./Sources/CreoUI/Generated/Tokens.swift) で確認できる (Style Dictionary が `bun run build:swift` で自動生成)。

## 設計メモ

- Color は UIKit の `UIColor` ではなく SwiftUI の `Color` で出力している。これは iOS / macOS / watchOS / tvOS 共通で使える唯一の色型のため (UIKit は iOS / tvOS のみ)。
- Typography は生値 (`CGFloat` / `Double`) と `.creoText()` modifier の両方を提供する。role が合う場面では modifier を推奨 (Dynamic Type / line-height が自動で正しくなる)。
- theme 切替は `Color(dynamicProvider:)` ではなく **`@Environment(\.creoTheme)` の値注入**で実現した (2026-07-30、Ladyland consumer feedback #4)。dynamicProvider は light/dark の 2 値しか表現できないが、Environment 注入なら 12 theme + 独自 theme を同じ経路で扱える。外観モード追従は `.creoTheme(_ family:)` が担う。

## License

Apache-2.0 — [LICENSE](https://github.com/chronista-club/creo-ui/blob/main/LICENSE)
