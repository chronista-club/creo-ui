import SwiftUI

#if canImport(UIKit)
    import UIKit
#elseif canImport(AppKit)
    import AppKit
#endif

public struct CreoTextModifier: ViewModifier {
    private let style: CreoTextStyle
    @ScaledMetric private var scaledSize: CGFloat

    public init(_ style: CreoTextStyle) {
        self.style = style
        _scaledSize = ScaledMetric(wrappedValue: style.size, relativeTo: style.relativeTo)
    }

    public func body(content: Content) -> some View {
        content
            .font(.system(size: scaledSize, weight: style.weight))
            .lineSpacing(extraLineSpacing)
    }

    // Subtract built-in system font leading so the CSS line-height multiplier is not double-counted.
    private var extraLineSpacing: CGFloat {
        max(0, style.lineHeight * scaledSize - Self.systemLineHeight(ofSize: scaledSize))
    }

    static func systemLineHeight(ofSize size: CGFloat) -> CGFloat {
        #if canImport(UIKit)
            return UIFont.systemFont(ofSize: size).lineHeight
        #elseif canImport(AppKit)
            let font = NSFont.systemFont(ofSize: size)
            return font.ascender - font.descender + font.leading
        #else
            return size * 1.2
        #endif
    }
}

public extension View {
    /// typography token を役割 (CreoTextStyle) で適用する
    func creoText(_ style: CreoTextStyle) -> some View {
        modifier(CreoTextModifier(style))
    }
}
