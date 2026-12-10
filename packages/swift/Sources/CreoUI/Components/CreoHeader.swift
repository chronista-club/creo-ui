import SwiftUI

public enum CreoHeaderVariant: String, CaseIterable, Sendable {
    case app
    case marketing
}

public enum CreoHeaderElevation: String, CaseIterable, Sendable {
    case none
    case s
    case m
}

public struct CreoHeader<Logo: View, Nav: View, Actions: View>: View {
    let variant: CreoHeaderVariant
    let elevation: CreoHeaderElevation
    let logo: Logo
    let nav: Nav
    let actions: Actions
    @Environment(\.creoTheme) private var theme

    public init(
        variant: CreoHeaderVariant = .app,
        elevation: CreoHeaderElevation = .s,
        @ViewBuilder logo: () -> Logo,
        @ViewBuilder nav: () -> Nav = { EmptyView() },
        @ViewBuilder actions: () -> Actions = { EmptyView() }
    ) {
        self.variant = variant
        self.elevation = elevation
        self.logo = logo()
        self.nav = nav()
        self.actions = actions()
    }

    public var body: some View {
        HStack(spacing: CreoUITokens.layoutGapSibling) {
            HStack(spacing: CreoUITokens.layoutGapTight) {
                logo
            }

            HStack(spacing: CreoUITokens.spacingM) {
                nav
            }

            Spacer()

            HStack(spacing: CreoUITokens.layoutGapTight) {
                actions
            }
        }
        .padding(.horizontal, horizontalPadding)
        .padding(.vertical, verticalPadding)
        .frame(minHeight: minHeight)
        .background(backgroundColor)
        .overlay(alignment: .bottom) {
            if elevation != .none {
                Rectangle()
                    .fill(theme.surfaceBorder)
                    .frame(height: 1)
            }
        }
        .shadow(
            color: elevation == .m ? .black.opacity(0.06) : .clear,
            radius: elevation == .m ? 4 : 0,
            y: elevation == .m ? 1 : 0
        )
    }

    private var horizontalPadding: CGFloat {
        variant == .marketing ? CreoUITokens.spacingXl : CreoUITokens.spacingL
    }

    private var verticalPadding: CGFloat {
        variant == .marketing ? CreoUITokens.spacingM : CreoUITokens.spacingS
    }

    private var minHeight: CGFloat {
        variant == .marketing ? 72 : CreoUITokens.layoutTargetTap
    }

    private var backgroundColor: Color {
        variant == .marketing ? theme.surfaceBgBase : theme.surfaceSurface
    }
}
