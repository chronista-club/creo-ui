import SwiftUI

public struct CreoTextStyle: Equatable, Sendable {
    /// Font size in pt (`CreoUITokens.typography*`).
    public var size: CGFloat
    public var weight: Font.Weight
    /// Dynamic Type scaling anchor (`@ScaledMetric relativeTo`).
    public var relativeTo: Font.TextStyle
    /// CSS `line-height` multiplier converted to `lineSpacing` by `CreoTextModifier`.
    public var lineHeight: CGFloat

    public init(
        size: CGFloat,
        weight: Font.Weight = .regular,
        relativeTo: Font.TextStyle = .body,
        lineHeight: CGFloat = CGFloat(CreoUITokens.typographyLineHeightNormal)
    ) {
        self.size = size
        self.weight = weight
        self.relativeTo = relativeTo
        self.lineHeight = lineHeight
    }
}

public extension CreoTextStyle {
    /// Hero title (72pt)
    static let titleHero = CreoTextStyle(
        size: CreoUITokens.typographyTitleHero,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightBold),
        relativeTo: .largeTitle,
        lineHeight: CGFloat(CreoUITokens.typographyLineHeightTight)
    )

    /// Page title — h1 (44pt)
    static let titlePage = CreoTextStyle(
        size: CreoUITokens.typographyTitlePage,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightBold),
        relativeTo: .largeTitle,
        lineHeight: CGFloat(CreoUITokens.typographyLineHeightTight)
    )

    /// Section title — h2 (32pt)
    static let titleSection = CreoTextStyle(
        size: CreoUITokens.typographyTitleSection,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightBold),
        relativeTo: .title,
        lineHeight: CGFloat(CreoUITokens.typographyLineHeightTight)
    )

    /// Subsection title — h3 (24pt)
    static let titleSubsection = CreoTextStyle(
        size: CreoUITokens.typographyTitleSubsection,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightSemibold),
        relativeTo: .title2,
        lineHeight: CGFloat(CreoUITokens.typographyLineHeightTight)
    )

    /// Card title — h4 / overlay title (20pt)
    static let titleCard = CreoTextStyle(
        size: CreoUITokens.typographyTitleCard,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightSemibold),
        relativeTo: .title3,
        lineHeight: CGFloat(CreoUITokens.typographyLineHeightTight)
    )

    /// Lead body (20pt)
    static let bodyLead = CreoTextStyle(
        size: CreoUITokens.typographyBodyLead,
        relativeTo: .title3
    )

    /// Default body (16pt)
    static let body = CreoTextStyle(size: CreoUITokens.typographyBodyDefault)

    /// Emphasis body (16pt semibold)
    static let bodyEmphasis = CreoTextStyle(
        size: CreoUITokens.typographyBodyEmphasis,
        weight: Font.Weight(creoWeight: CreoUITokens.typographyWeightSemibold)
    )

    /// Helper text (14pt)
    static let bodyHelper = CreoTextStyle(
        size: CreoUITokens.typographyBodyHelper,
        relativeTo: .subheadline
    )

    /// Caption (12pt)
    static let bodyCaption = CreoTextStyle(
        size: CreoUITokens.typographyBodyCaption,
        relativeTo: .caption
    )
}

public extension Font.Weight {
    /// Map numeric DTCG fontWeight (100–900) to nearest `Font.Weight`.
    init(creoWeight value: Double) {
        switch value {
        case ..<150: self = .ultraLight
        case ..<250: self = .thin
        case ..<350: self = .light
        case ..<450: self = .regular
        case ..<550: self = .medium
        case ..<650: self = .semibold
        case ..<750: self = .bold
        case ..<850: self = .heavy
        default: self = .black
        }
    }
}
