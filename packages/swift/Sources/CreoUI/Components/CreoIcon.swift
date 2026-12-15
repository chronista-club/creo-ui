import SwiftUI

public struct CreoIconShape: Shape {
    public let name: CreoIconName

    public init(_ name: CreoIconName) {
        self.name = name
    }

    public func path(in rect: CGRect) -> Path {
        let side = min(rect.width, rect.height)
        let scale = side / 256
        let transform = CGAffineTransform(
            a: scale, b: 0, c: 0, d: scale,
            tx: rect.midX - side / 2, ty: rect.midY - side / 2
        )
        return name.path.applying(transform)
    }
}

public struct CreoIcon: View {
    public let name: CreoIconName
    public let size: CGFloat

    public init(_ name: CreoIconName, size: CGFloat = CreoUITokens.typographyIconS) {
        self.name = name
        self.size = size
    }

    public var body: some View {
        CreoIconShape(name)
            .fill(.foreground)
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}
