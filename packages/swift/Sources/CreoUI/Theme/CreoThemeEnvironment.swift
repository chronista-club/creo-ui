import SwiftUI

private struct CreoThemeKey: EnvironmentKey {
    static let defaultValue: CreoTheme = .mintDark
}

public extension EnvironmentValues {
    /// 現在の CreoTheme。default は .mintDark (Creo Design System default)
    var creoTheme: CreoTheme {
        get { self[CreoThemeKey.self] }
        set { self[CreoThemeKey.self] = newValue }
    }
}

public extension View {
    /// theme を固定で注入する (外観モードに追従しない)
    func creoTheme(_ theme: CreoTheme) -> some View {
        environment(\.creoTheme, theme)
    }

    /// family を注入し、light/dark は colorScheme (外観モード) に追従させる
    func creoTheme(_ family: CreoThemeFamily) -> some View {
        modifier(CreoThemeFamilyModifier(family: family))
    }
}

private struct CreoThemeFamilyModifier: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme
    let family: CreoThemeFamily

    func body(content: Content) -> some View {
        content.environment(\.creoTheme, colorScheme == .dark ? family.dark : family.light)
    }
}
