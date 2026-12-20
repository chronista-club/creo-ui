import SwiftUI

/// Router-agnostic な Rail System (`column` 既定 48pt + `peek` 既定 240pt)。
///
/// - 選択中 Rail は `pathname` から `selectRailId` (最長 prefix 一致) で一意に導出する (`PL-4`)。
/// - `region == .rightEdge` では column と peek の並び・境界線を自動反転し、どちらの端でも peek は `center` 側に向かって開く。
/// - `resizing == true` の間は幅アニメーションを抑止し、ドラッグリサイズの手触り遅延を防ぐ (`PL-5`)。
/// - `showsHoverLabel == true` (既定) のとき、アイコンにホバーした瞬間に `center` 側へラベルのピルを浮かべる
///   (`CURailHoverCallout`)。ピルはヒットテストを持たず、peek / `center` のクリックを妨げない。
public struct CURail: View {
    public static let defaultColumnWidth: CGFloat = 48
    public static let defaultPeekWidth: CGFloat = 240

    private let registry: [CURailDef]
    private let pathname: String
    private let onNavigate: (String) -> Void
    private let resolveLabel: ((String) -> String)?
    private let region: CURailRegion
    private let peekWidth: CGFloat
    private let columnWidth: CGFloat
    private let resizing: Bool
    private let peekOpen: Bool
    private let columnCenter: AnyView?
    private let columnBottom: AnyView?
    private let peekFooter: AnyView?
    private let showsHoverLabel: Bool

    @Environment(\.creoTheme) private var theme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(
        registry: [CURailDef],
        pathname: String,
        onNavigate: @escaping (String) -> Void,
        resolveLabel: ((String) -> String)? = nil,
        region: CURailRegion = .leftEdge,
        peekWidth: CGFloat = CURail.defaultPeekWidth,
        columnWidth: CGFloat = CURail.defaultColumnWidth,
        resizing: Bool = false,
        peekOpen: Bool = true,
        columnCenter: AnyView? = nil,
        columnBottom: AnyView? = nil,
        peekFooter: AnyView? = nil,
        showsHoverLabel: Bool = true
    ) {
        self.registry = registry
        self.pathname = pathname
        self.onNavigate = onNavigate
        self.resolveLabel = resolveLabel
        self.region = region
        self.peekWidth = peekWidth
        self.columnWidth = columnWidth
        self.resizing = resizing
        self.peekOpen = peekOpen
        self.columnCenter = columnCenter
        self.columnBottom = columnBottom
        self.peekFooter = peekFooter
        self.showsHoverLabel = showsHoverLabel
    }

    private var orderedRails: [CURailDef] {
        cuRailsByOrder(registry)
    }

    private var topRails: [CURailDef] {
        orderedRails.filter { $0.anchor == .top }
    }

    private var bottomRails: [CURailDef] {
        orderedRails.filter { $0.anchor == .bottom }
    }

    private var selectedId: String? {
        selectRailId(pathname: pathname, registry: registry)
    }

    private var selectedRail: CURailDef? {
        cuRailById(registry, id: selectedId)
    }

    private var isExpanded: Bool {
        CURailState.isExpanded(pathname: pathname, registry: registry, peekOpen: peekOpen)
    }

    public var body: some View {
        HStack(spacing: 0) {
            // ホバーピルは列の外 (peek 側) へはみ出すため、列を peek より手前に重ねる。
            // 列には `.clipped()` を掛けないこと (ピルが切れる)。
            if region == .leftEdge {
                columnView.zIndex(2)
                peekView.zIndex(1)
            } else {
                peekView.zIndex(1)
                columnView.zIndex(2)
            }
        }
        .frame(maxHeight: .infinity)
        .animation(resizing || reduceMotion ? nil : .snappy(duration: 0.18), value: isExpanded)
        .transaction { transaction in
            if resizing || reduceMotion {
                transaction.animation = nil
            }
        }
    }

    private var columnView: some View {
        VStack(spacing: CreoUITokens.spacingXs) {
            VStack(spacing: CreoUITokens.spacingXs) {
                ForEach(topRails) { rail in
                    CURailIconButton(
                        rail: rail,
                        label: label(for: rail),
                        isSelected: rail.id == selectedId,
                        region: region,
                        columnWidth: columnWidth,
                        showsHoverLabel: showsHoverLabel,
                        onTap: { onNavigate(rail.route) }
                    )
                }
            }

            if let columnCenter {
                ScrollView(.vertical, showsIndicators: false) {
                    columnCenter
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Spacer(minLength: 0)
            }

            if columnBottom != nil || !bottomRails.isEmpty {
                VStack(spacing: CreoUITokens.spacingXs) {
                    if let columnBottom {
                        columnBottom
                    }
                    ForEach(bottomRails) { rail in
                        CURailIconButton(
                            rail: rail,
                            label: label(for: rail),
                            isSelected: rail.id == selectedId,
                            region: region,
                            columnWidth: columnWidth,
                            showsHoverLabel: showsHoverLabel,
                            onTap: { onNavigate(rail.route) }
                        )
                    }
                }
            }
        }
        .padding(.vertical, CreoUITokens.spacingXs)
        .frame(width: columnWidth)
        .frame(maxHeight: .infinity)
        .background(theme.surfaceBgSubtle)
        .overlay(alignment: region == .leftEdge ? .trailing : .leading) {
            Rectangle()
                .fill(theme.surfaceBorder)
                .frame(width: 1)
        }
    }

    @ViewBuilder
    private var peekView: some View {
        if isExpanded, let peekBuilder = selectedRail?.peek {
            VStack(spacing: 0) {
                peekBuilder()
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                if let peekFooter {
                    peekFooter
                }
            }
            .frame(width: max(120, peekWidth))
            .frame(maxHeight: .infinity)
            .background(theme.surfaceSurface)
            .clipped()
            .overlay(alignment: region == .leftEdge ? .trailing : .leading) {
                Rectangle()
                    .fill(theme.surfaceBorder)
                    .frame(width: 1)
            }
        }
    }

    private func label(for rail: CURailDef) -> String {
        resolveLabel?(rail.labelKey) ?? rail.labelKey
    }
}

private struct CURailIconButton: View {
    let rail: CURailDef
    let label: String
    let isSelected: Bool
    let region: CURailRegion
    let columnWidth: CGFloat
    let showsHoverLabel: Bool
    let onTap: () -> Void

    private static let iconSide: CGFloat = 40

    @Environment(\.creoTheme) private var theme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    var body: some View {
        Button(action: onTap) {
            ZStack(alignment: .topTrailing) {
                rail.icon()
                    .foregroundColor(foregroundColor)
                    .frame(width: Self.iconSide, height: Self.iconSide)
                    .background(
                        RoundedRectangle(cornerRadius: CreoUITokens.radiusM)
                            .fill(backgroundColor)
                    )
                    .overlay(alignment: region == .leftEdge ? .leading : .trailing) {
                        if isSelected {
                            Capsule()
                                .fill(theme.brandPrimary)
                                .frame(width: 3, height: 18)
                        }
                    }

                if let badge = rail.badge, !badge.isEmpty {
                    Text(badge)
                        .font(.system(size: 9, weight: .bold, design: .rounded))
                        .foregroundColor(theme.surfaceBgBase)
                        .padding(.horizontal, 4)
                        .padding(.vertical, 1)
                        .background(Capsule().fill(theme.brandSecondary))
                        .offset(x: 2, y: 2)
                }
            }
            .contentShape(RoundedRectangle(cornerRadius: CreoUITokens.radiusM))
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
        .help(CURailHoverCallout.helpText(showsHoverLabel: showsHoverLabel, label: label))
        #if os(macOS) || os(iOS)
        .onHover { hovering in
            isHovered = hovering
        }
        #endif
        .overlay(alignment: calloutAlignment) {
            if CURailHoverCallout.isVisible(showsHoverLabel: showsHoverLabel, isHovered: isHovered, label: label) {
                hoverCallout
            }
        }
        .zIndex(isHovered ? 1 : 0)
    }

    /// ピルをボタンの「center 側の端」に揃え、そこから `gap` だけ外へ押し出す。
    private var calloutAlignment: Alignment {
        CURailHoverCallout.expansionEdge(for: region) == .trailing ? .trailing : .leading
    }

    private var hoverCallout: some View {
        let gap = CURailHoverCallout.gap(columnWidth: columnWidth, iconSide: Self.iconSide)
        return Text(label)
            .font(.system(size: 12, weight: .medium))
            .foregroundColor(theme.textPrimary)
            .lineLimit(1)
            .fixedSize(horizontal: true, vertical: false)
            .padding(.horizontal, 9)
            .padding(.vertical, 4)
            .background(
                RoundedRectangle(cornerRadius: CreoUITokens.radiusS)
                    .fill(theme.surfaceSurface)
            )
            .overlay(
                RoundedRectangle(cornerRadius: CreoUITokens.radiusS)
                    .stroke(theme.surfaceBorder, lineWidth: 1)
            )
            .shadow(color: Color.black.opacity(0.18), radius: 4, x: 0, y: 1)
            // trailing 展開: ピル leading をボタン trailing + gap へ / leading 展開: ピル trailing をボタン leading - gap へ。
            // 互いのガイドを上書きし合うので、`d[.leading]` / `d[.trailing]` ではなく `d.width` 基準で書く。
            .alignmentGuide(HorizontalAlignment.trailing) { _ in -gap }
            .alignmentGuide(HorizontalAlignment.leading) { d in d.width + gap }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }

    private var backgroundColor: Color {
        if isSelected {
            return theme.brandPrimarySubtle
        }
        if isHovered {
            return theme.surfaceBgEmphasis
        }
        return .clear
    }

    private var foregroundColor: Color {
        if isSelected {
            return theme.brandPrimary
        }
        if isHovered {
            return theme.textPrimary
        }
        return theme.textSecondary
    }
}
