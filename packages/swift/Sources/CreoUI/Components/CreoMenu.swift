import SwiftUI

public enum CreoMenuItemVariant: String, CaseIterable, Sendable {
    case `default`
    case destructive
}

public struct CreoMenuItem: View {
    let label: String
    let variant: CreoMenuItemVariant
    let action: () -> Void
    @Environment(\.creoTheme) private var theme

    public init(
        _ label: String,
        variant: CreoMenuItemVariant = .default,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.variant = variant
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Text(label)
                .foregroundColor(textColor)
        }
    }

    private var textColor: Color {
        switch variant {
        case .default: return theme.textPrimary
        case .destructive: return theme.semanticError
        }
    }
}

#if !os(watchOS)
public struct CreoMenu<Label: View, Content: View>: View {
    let label: Label
    let content: Content

    public init(
        @ViewBuilder label: () -> Label,
        @ViewBuilder content: () -> Content
    ) {
        self.label = label()
        self.content = content()
    }

    public var body: some View {
        Menu {
            content
        } label: {
            label
        }
        .menuStyle(.borderlessButton)
    }
}

public extension CreoMenu where Label == HStack<TupleView<(Text, Image)>> {
    init(
        _ title: String,
        icon: String = "ellipsis",
        @ViewBuilder content: () -> Content
    ) {
        self.init(
            label: {
                HStack {
                    Text(title)
                    Image(systemName: icon)
                }
            },
            content: content
        )
    }
}
#endif
