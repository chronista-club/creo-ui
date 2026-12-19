import SwiftUI

/// `CUPinnableTabBar` に渡す 1 タブ分の表示情報。
public struct CUPinnableTabItem<ID: Hashable>: Identifiable, Equatable {
    public let id: ID
    public let title: String
    /// タイトル横に小さく添える補足（例: パート名 `"Kbd"`）。
    public let subtitle: String?
    public let systemImage: String?
    /// `false` のタブは未ピンの追従プレビュー枠として破線・イタリックで描く。
    public let isPinned: Bool

    public init(
        id: ID,
        title: String,
        subtitle: String? = nil,
        systemImage: String? = nil,
        isPinned: Bool
    ) {
        self.id = id
        self.title = title
        self.subtitle = subtitle
        self.systemImage = systemImage
        self.isPinned = isPinned
    }
}

/// ピン留めタブ × N ＋ 追従プレビュー × 1 のタブバー。
///
/// 状態は持たない（表示専用）。並びと `isPinned` は呼び出し側が
/// `CUPinnableTabState.orderedIDs` / `isPinned(_:)` から組み立てて渡す。
///
/// 角の規律: 区画（バー外帯）は直角、クリックできる個体（タブチップ）は `radiusS` の角丸。
public struct CUPinnableTabBar<ID: Hashable, Leading: View, Trailing: View>: View {
    private let items: [CUPinnableTabItem<ID>]
    private let activeID: ID?
    private let rhythm: CreoRhythm
    private let onSelect: (ID) -> Void
    private let onTogglePin: (ID) -> Void
    private let onClose: ((ID) -> Void)?
    private let leading: Leading
    private let trailing: Trailing

    @Environment(\.creoTheme) private var theme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(
        items: [CUPinnableTabItem<ID>],
        activeID: ID?,
        rhythm: CreoRhythm = .interaction,
        onSelect: @escaping (ID) -> Void,
        onTogglePin: @escaping (ID) -> Void,
        onClose: ((ID) -> Void)? = nil,
        @ViewBuilder leading: () -> Leading,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.items = items
        self.activeID = activeID
        self.rhythm = rhythm
        self.onSelect = onSelect
        self.onTogglePin = onTogglePin
        self.onClose = onClose
        self.leading = leading()
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: CreoUITokens.spacingXs) {
            leading
            ScrollViewReader { proxy in
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: CreoUITokens.spacingXs) {
                        ForEach(items) { item in
                            CUPinnableTabChip(
                                item: item,
                                isActive: item.id == activeID,
                                onSelect: { onSelect(item.id) },
                                onTogglePin: { onTogglePin(item.id) },
                                onClose: onClose.map { close in { close(item.id) } }
                            )
                            .id(item.id)
                        }
                    }
                    .padding(.vertical, CreoUITokens.spacingXs)
                }
                .onChange(of: activeID, initial: true) { _, newValue in
                    guard let newValue else { return }
                    withAnimation(rhythm.animation(reduceMotion: reduceMotion)) {
                        proxy.scrollTo(newValue)
                    }
                }
            }
            trailing
        }
        .padding(.horizontal, CreoUITokens.spacingXs)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Rectangle().fill(theme.surfaceBgSubtle))
        .overlay(alignment: .bottom) {
            Rectangle()
                .fill(theme.surfaceBorder)
                .frame(height: 1)
        }
        .animation(rhythm.animation(reduceMotion: reduceMotion), value: items)
        .animation(rhythm.animation(reduceMotion: reduceMotion), value: activeID)
    }
}

public extension CUPinnableTabBar where Leading == EmptyView, Trailing == EmptyView {
    init(
        items: [CUPinnableTabItem<ID>],
        activeID: ID?,
        rhythm: CreoRhythm = .interaction,
        onSelect: @escaping (ID) -> Void,
        onTogglePin: @escaping (ID) -> Void,
        onClose: ((ID) -> Void)? = nil
    ) {
        self.init(
            items: items,
            activeID: activeID,
            rhythm: rhythm,
            onSelect: onSelect,
            onTogglePin: onTogglePin,
            onClose: onClose,
            leading: { EmptyView() },
            trailing: { EmptyView() }
        )
    }
}

public extension CUPinnableTabBar where Trailing == EmptyView {
    init(
        items: [CUPinnableTabItem<ID>],
        activeID: ID?,
        rhythm: CreoRhythm = .interaction,
        onSelect: @escaping (ID) -> Void,
        onTogglePin: @escaping (ID) -> Void,
        onClose: ((ID) -> Void)? = nil,
        @ViewBuilder leading: () -> Leading
    ) {
        self.init(
            items: items,
            activeID: activeID,
            rhythm: rhythm,
            onSelect: onSelect,
            onTogglePin: onTogglePin,
            onClose: onClose,
            leading: leading,
            trailing: { EmptyView() }
        )
    }
}

public extension CUPinnableTabBar where Leading == EmptyView {
    init(
        items: [CUPinnableTabItem<ID>],
        activeID: ID?,
        rhythm: CreoRhythm = .interaction,
        onSelect: @escaping (ID) -> Void,
        onTogglePin: @escaping (ID) -> Void,
        onClose: ((ID) -> Void)? = nil,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.init(
            items: items,
            activeID: activeID,
            rhythm: rhythm,
            onSelect: onSelect,
            onTogglePin: onTogglePin,
            onClose: onClose,
            leading: { EmptyView() },
            trailing: trailing
        )
    }
}

/// 1 タブ分のチップ。選択・ピン・閉じるを兄弟の Button に分け、Button の入れ子を作らない。
private struct CUPinnableTabChip<ID: Hashable>: View {
    let item: CUPinnableTabItem<ID>
    let isActive: Bool
    let onSelect: () -> Void
    let onTogglePin: () -> Void
    let onClose: (() -> Void)?

    @Environment(\.creoTheme) private var theme
    @State private var isHovered = false

    private var shape: RoundedRectangle {
        RoundedRectangle(cornerRadius: CreoUITokens.radiusS)
    }

    var body: some View {
        HStack(spacing: CreoUITokens.spacingXs) {
            Button(action: onSelect) {
                HStack(spacing: CreoUITokens.spacingXs) {
                    if let systemImage = item.systemImage {
                        Image(systemName: systemImage)
                            .font(.system(size: CreoUITokens.typographySizeXs))
                    }
                    Text(item.title)
                        .font(.system(size: CreoUITokens.typographySizeXs, weight: isActive ? .semibold : .regular))
                        .italic(!item.isPinned)
                        .lineLimit(1)
                    if let subtitle = item.subtitle {
                        Text(subtitle)
                            .font(.system(size: CreoUITokens.typographySizeXs))
                            .foregroundColor(theme.textTertiary)
                            .lineLimit(1)
                    }
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(item.subtitle.map { "\(item.title) \($0)" } ?? item.title)
            .accessibilityAddTraits(isActive ? .isSelected : [])

            Button(action: onTogglePin) {
                Image(systemName: item.isPinned ? "pin.fill" : "pin")
                    .font(.system(size: CreoUITokens.typographySizeXs))
                    .foregroundColor(item.isPinned ? theme.brandPrimary : theme.textTertiary)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(item.isPinned ? "\(item.title) のピン留めを外す" : "\(item.title) をピン留め")
            .help(item.isPinned ? "ピン留めを外す" : "ピン留め")

            if let onClose {
                Button(action: onClose) {
                    Image(systemName: "xmark")
                        .font(.system(size: CreoUITokens.typographySizeXs))
                        .foregroundColor(theme.textTertiary)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("\(item.title) を閉じる")
                .help("閉じる")
            }
        }
        .foregroundColor(isActive ? theme.textPrimary : theme.textSecondary)
        .padding(.horizontal, CreoUITokens.spacingS)
        .frame(minHeight: CreoUITokens.layoutTargetHit)
        .background(shape.fill(backgroundColor))
        .overlay(shape.strokeBorder(borderColor, style: borderStyle))
        .contentShape(shape)
        #if os(macOS) || os(iOS)
        .onHover { hovering in
            isHovered = hovering
        }
        #endif
    }

    private var backgroundColor: Color {
        if isActive {
            return theme.surfaceSurface
        }
        if isHovered {
            return theme.surfaceBgEmphasis
        }
        return item.isPinned ? theme.surfaceBgEmphasis.opacity(0.5) : .clear
    }

    private var borderColor: Color {
        if isActive {
            return theme.brandPrimary
        }
        return item.isPinned ? theme.surfaceBorderSubtle : theme.surfaceBorder
    }

    private var borderStyle: StrokeStyle {
        if !item.isPinned {
            return StrokeStyle(lineWidth: 1, dash: [3, 2])
        }
        return StrokeStyle(lineWidth: isActive ? 1.5 : 1)
    }
}
