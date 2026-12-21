import SwiftUI

/// アプリ定義の Rail 分類タグ (`PL-3` / `PL-8`: primitive は意味づけしない)。
public typealias CURailAspect = String

/// Rail column 内の上下アンカー起点 (既定: `.top`)。
public enum CURailAnchor: String, CaseIterable, Codable, Sendable {
    case top
    case bottom
}

/// `CURail` レジストリの 1 エントリ定義 (`@chronista-club/creo-ui/shells` `RailDef` の Swift 対称型)。
///
/// - `peek == nil` のエントリはステージ直行 Rail として振る舞い、選択時に `onNavigate(route)` で
///   `center` 等を切り替えつつ空の peek ドロワーを開かない。
/// - `peek != nil` のエントリは `peekOpen == true` のとき `center` 側へ peek パネルを展開する。
public struct CURailDef: Identifiable {
    public let id: String
    public let icon: () -> AnyView
    /// i18n キー (`CURail.resolveLabel` 未指定時はそのままラベルとして使用)。
    public let labelKey: String
    /// 主 route (`selectRailId` の照合対象 — `PL-4` 唯一の選択 SSOT)。
    public let route: String
    /// Rail column 内での昇順表示順。
    public let order: Int
    public let aspect: CURailAspect?
    public let anchor: CURailAnchor
    public let badge: String?
    public let peek: (() -> AnyView)?

    public init(
        id: String,
        icon: @escaping () -> AnyView,
        labelKey: String,
        route: String,
        order: Int,
        aspect: CURailAspect? = nil,
        anchor: CURailAnchor = .top,
        badge: String? = nil,
        peek: (() -> AnyView)? = nil
    ) {
        self.id = id
        self.icon = icon
        self.labelKey = labelKey
        self.route = route
        self.order = order
        self.aspect = aspect
        self.anchor = anchor
        self.badge = badge
        self.peek = peek
    }

    /// SF Symbols 名からアイコンを生成する簡易イニシャライザ。
    public init(
        id: String,
        systemImage: String,
        labelKey: String,
        route: String,
        order: Int,
        aspect: CURailAspect? = nil,
        anchor: CURailAnchor = .top,
        badge: String? = nil,
        peek: (() -> AnyView)? = nil
    ) {
        self.init(
            id: id,
            icon: {
                AnyView(
                    Image(systemName: systemImage)
                        .font(.system(size: CreoUITokens.typographyIconXs, weight: .medium))
                )
            },
            labelKey: labelKey,
            route: route,
            order: order,
            aspect: aspect,
            anchor: anchor,
            badge: badge,
            peek: peek
        )
    }
}

/// `order` 昇順に並べた非破壊コピーを返す (`railsByOrder` 対称)。
public func cuRailsByOrder(_ registry: [CURailDef]) -> [CURailDef] {
    registry.enumerated()
        .sorted { lhs, rhs in
            if lhs.element.order != rhs.element.order {
                return lhs.element.order < rhs.element.order
            }
            return lhs.offset < rhs.offset
        }
        .map(\.element)
}

/// `id` から `CURailDef` を検索する (未指定・未発見時は `nil`)。
public func cuRailById(_ registry: [CURailDef], id: String?) -> CURailDef? {
    guard let id, !id.isEmpty else { return nil }
    return registry.first { $0.id == id }
}

/// `pathname` から path-segment 境界の最長 prefix 一致で選択中 Rail ID を導出する (`PL-4`)。
/// いずれの `route` にも一致しなければ `nil` を返す。
public func selectRailId(pathname: String, registry: [CURailDef]) -> String? {
    var best: CURailDef?
    for rail in registry {
        let isPrefix = pathname == rail.route || pathname.hasPrefix("\(rail.route)/")
        guard isPrefix else { continue }
        if let currentBest = best {
            if rail.route.count > currentBest.route.count {
                best = rail
            }
        } else {
            best = rail
        }
    }
    return best?.id
}

/// `CURail` の選択・展開に関する純粋状態導出ヘルパ。
public enum CURailState {
    /// 指定 `pathname` と `peekOpen` において peek ドロワーを展開すべきかを返す (`PL-5`)。
    /// 選択中 Rail が存在し、かつ `peek` コンテンツを持ち、かつ `peekOpen == true` のときのみ展開する。
    public static func isExpanded(
        pathname: String,
        registry: [CURailDef],
        peekOpen: Bool
    ) -> Bool {
        guard peekOpen else { return false }
        let selectedId = selectRailId(pathname: pathname, registry: registry)
        guard let selected = cuRailById(registry, id: selectedId) else { return false }
        return selected.peek != nil
    }
}

/// `CURail` のホバー即応ピルラベル (コールアウト) に関する純粋導出ヘルパ。
///
/// OS 標準の `.help` ツールチップは表示まで約 1.5 秒かかるため、48pt のアイコンのみ列では
/// 「どのアイコンが何か」が分かりにくい。ホバーした瞬間 (遅延 0 秒) に列の外側 (`center` 側) へ
/// 1 行のピルラベルを浮かべる。
public enum CURailHoverCallout {
    /// ピルを描画すべきかを返す。opt-in 済み・ホバー中・ラベルが空でない、の 3 条件をすべて満たすときのみ表示する。
    public static func isVisible(showsHoverLabel: Bool, isHovered: Bool, label: String) -> Bool {
        showsHoverLabel && isHovered && !label.isEmpty
    }

    /// ピルが飛び出す向き。peek と同じく常に `center` 側へ向かう
    /// (`leftEdge` → trailing / 右、`rightEdge` → leading / 左)。
    public static func expansionEdge(for region: CURailRegion) -> HorizontalEdge {
        switch region {
        case .leftEdge: .trailing
        case .rightEdge: .leading
        }
    }

    /// アイコン端からピル端までの距離。列 (`columnWidth`) の境界をまたいだうえで `spacingXs` だけ離す。
    public static func gap(columnWidth: CGFloat, iconSide: CGFloat) -> CGFloat {
        max(0, (columnWidth - iconSide) / 2) + CreoUITokens.spacingXs
    }

    /// アイコンボタンに付ける `.help` 文字列。ピルを出す設定なら遅れて出る OS ツールチップと
    /// 二重表示にならないよう空にし、opt-out 時は従来どおりラベルを OS ツールチップに委ねる。
    public static func helpText(showsHoverLabel: Bool, label: String) -> String {
        showsHoverLabel ? "" : label
    }
}
