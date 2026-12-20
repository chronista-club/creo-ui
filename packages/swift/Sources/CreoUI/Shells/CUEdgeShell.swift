import SwiftUI

/// `upEdge` / `downEdge` の横方向スパン方式。
public enum CUEdgeHorizontalSpan: String, CaseIterable, Codable, Sendable {
    /// ウィンドウ全幅に広げる (ツールバー・グローバルバー向け)。
    case full
    /// `leftEdge` と `rightEdge` の間 (`center` 列) に収める (`CURail` を下端まで貫通させたい場合)。
    case center
}

/// 4 つの edge (`upEdge` / `leftEdge` / `rightEdge` / `downEdge`) が `center` を囲む Edge Ring (`PL-1` / `PL-2`)。
///
/// `EmptyView` の edge は描画を省略し幅・高さ 0 に畳まれるため、`center` が自動的に最大化される。
/// 既定では `upEdge` はウィンドウ全幅 (`full`)、`downEdge` は左右 Rail の間 (`center`) に配置され、
/// 左右の `CURail` (および `anchor: .bottom` アイコンや縦長インスペクタ) が `downEdge` の開閉で揺れない。
public struct CUEdgeShell<
    Center: View,
    UpEdge: View,
    LeftEdge: View,
    RightEdge: View,
    DownEdge: View
>: View {
    private let center: Center
    private let upEdge: UpEdge
    private let leftEdge: LeftEdge
    private let rightEdge: RightEdge
    private let downEdge: DownEdge
    private let upEdgeSpan: CUEdgeHorizontalSpan
    private let downEdgeSpan: CUEdgeHorizontalSpan
    @Environment(\.creoTheme) private var theme

    public init(
        upEdgeSpan: CUEdgeHorizontalSpan = .full,
        downEdgeSpan: CUEdgeHorizontalSpan = .center,
        @ViewBuilder center: () -> Center,
        @ViewBuilder upEdge: () -> UpEdge = { EmptyView() },
        @ViewBuilder leftEdge: () -> LeftEdge = { EmptyView() },
        @ViewBuilder rightEdge: () -> RightEdge = { EmptyView() },
        @ViewBuilder downEdge: () -> DownEdge = { EmptyView() }
    ) {
        self.upEdgeSpan = upEdgeSpan
        self.downEdgeSpan = downEdgeSpan
        self.center = center()
        self.upEdge = upEdge()
        self.leftEdge = leftEdge()
        self.rightEdge = rightEdge()
        self.downEdge = downEdge()
    }

    public var body: some View {
        VStack(spacing: 0) {
            if upEdgeSpan == .full && UpEdge.self != EmptyView.self {
                upEdge
            }

            // 左右の Rail (`CURail`) はホバーピルを `center` 側へはみ出させるため、`center` 列 (zIndex 0) より手前に重ねる。
            HStack(spacing: 0) {
                if LeftEdge.self != EmptyView.self {
                    leftEdge
                        .zIndex(10)
                }

                VStack(spacing: 0) {
                    if upEdgeSpan == .center && UpEdge.self != EmptyView.self {
                        upEdge
                    }

                    center
                        .frame(maxWidth: .infinity, maxHeight: .infinity)

                    if downEdgeSpan == .center && DownEdge.self != EmptyView.self {
                        downEdge
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)

                if RightEdge.self != EmptyView.self {
                    rightEdge
                        .zIndex(10)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)

            if downEdgeSpan == .full && DownEdge.self != EmptyView.self {
                downEdge
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(theme.surfaceBgBase)
    }
}
