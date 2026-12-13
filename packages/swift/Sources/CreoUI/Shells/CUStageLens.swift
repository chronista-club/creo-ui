import SwiftUI

/// 4兄弟 (`Ladyland` / `DarkNight` / `FloorBurst` / `lnx`) 共通の 3 時間視点レンズ。
///
/// 「同じステージ・同じ対象を、制作の時間軸 (`pre -> now -> post`) に応じて異なる姿勢で見る」UX を表す:
/// - `compose` (`Compose`, 7文字): 仕込み・パッチ構築・ルーティング・マクロ割当
/// - `perform` (`Perform`, 7文字): 本番演奏・誤操作ロック (`isPerformanceLocked == true`)・最大ステージ
/// - `produce` (`Produce`, 7文字): 録音/バウンス・ミックスバランス・マスタリング仕上げ・スナップショット確定
public enum CUStageLens: String, CaseIterable, Codable, Identifiable, Sendable {
    case compose
    case perform
    case produce

    public var id: String { rawValue }

    /// 英語既定タイトル (7・7・7 文字の等幅リズム)。
    public var defaultTitle: String {
        switch self {
        case .compose: return "Compose"
        case .perform: return "Perform"
        case .produce: return "Produce"
        }
    }

    /// 各時間視点を象徴する SF Symbol 名。
    public var systemImage: String {
        switch self {
        case .compose: return "slider.horizontal.below.rectangle"
        case .perform: return "bolt.horizontal.fill"
        case .produce: return "waveform.badge.mic"
        }
    }

    /// 本番演奏中の破壊的編集ロック対象レンズか (`Perform` のみ `true`)。
    public var isPerformanceLocked: Bool {
        self == .perform
    }
}

/// `upEdge` 等に配置する `Compose -> Perform -> Produce` 切替ピッカー。
public struct CUStageLensPicker: View {
    @Binding private var selection: CUStageLens
    private let resolveTitle: ((CUStageLens) -> String)?
    private let showsIcons: Bool

    @Environment(\.creoTheme) private var theme

    public init(
        selection: Binding<CUStageLens>,
        showsIcons: Bool = true,
        resolveTitle: ((CUStageLens) -> String)? = nil
    ) {
        self._selection = selection
        self.showsIcons = showsIcons
        self.resolveTitle = resolveTitle
    }

    public var body: some View {
        HStack(spacing: 2) {
            ForEach(CUStageLens.allCases) { lens in
                let isSelected = selection == lens
                Button {
                    selection = lens
                } label: {
                    HStack(spacing: CreoUITokens.layoutGapTight) {
                        if showsIcons {
                            Image(systemName: lens.systemImage)
                                .font(.system(size: 11, weight: .semibold))
                        }
                        Text(resolveTitle?(lens) ?? lens.defaultTitle)
                            .font(.system(size: 12, weight: isSelected ? .semibold : .medium))
                    }
                    .foregroundColor(foregroundColor(for: lens, isSelected: isSelected))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 5)
                    .background(
                        RoundedRectangle(cornerRadius: CreoUITokens.radiusS)
                            .fill(backgroundColor(for: lens, isSelected: isSelected))
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: CreoUITokens.radiusS)
                            .stroke(borderColor(for: lens, isSelected: isSelected), lineWidth: isSelected ? 1 : 0)
                    )
                    .contentShape(RoundedRectangle(cornerRadius: CreoUITokens.radiusS))
                }
                .buttonStyle(.plain)
                .accessibilityLabel(resolveTitle?(lens) ?? lens.defaultTitle)
                .accessibilityAddTraits(isSelected ? .isSelected : [])
            }
        }
        .padding(2)
        .background(
            RoundedRectangle(cornerRadius: CreoUITokens.radiusM)
                .fill(theme.surfaceBgSubtle)
        )
        .overlay(
            RoundedRectangle(cornerRadius: CreoUITokens.radiusM)
                .stroke(theme.surfaceBorder, lineWidth: 1)
        )
    }

    private func backgroundColor(for lens: CUStageLens, isSelected: Bool) -> Color {
        guard isSelected else { return .clear }
        switch lens {
        case .compose:
            return theme.brandPrimarySubtle
        case .perform:
            return theme.semanticSuccessSubtle
        case .produce:
            return theme.brandSecondarySubtle
        }
    }

    private func foregroundColor(for lens: CUStageLens, isSelected: Bool) -> Color {
        guard isSelected else { return theme.textSecondary }
        switch lens {
        case .compose:
            return theme.brandPrimary
        case .perform:
            return theme.semanticSuccessText
        case .produce:
            return theme.brandSecondary
        }
    }

    private func borderColor(for lens: CUStageLens, isSelected: Bool) -> Color {
        guard isSelected else { return .clear }
        switch lens {
        case .compose:
            return theme.brandPrimary.opacity(0.45)
        case .perform:
            return theme.semanticSuccess.opacity(0.55)
        case .produce:
            return theme.brandSecondary.opacity(0.45)
        }
    }
}
