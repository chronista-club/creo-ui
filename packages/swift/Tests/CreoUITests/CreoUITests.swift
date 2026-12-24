import XCTest
import SwiftUI
@testable import CreoUI

final class CreoUITests: XCTestCase {
    func testVersion() {
        XCTAssertEqual(CreoUI.version, "0.0.1")
    }

    func testSpacingMdIs16() {
        XCTAssertEqual(CreoUITokens.spacingM, 16.0, accuracy: 0.001)
    }

    func testMarginMdMatchesSpacingMd() {
        XCTAssertEqual(CreoUITokens.marginM, CreoUITokens.spacingM, accuracy: 0.001)
    }

    func testLayoutTargetTapIs44pt() {
        XCTAssertEqual(CreoUITokens.layoutTargetTap, 44.0, accuracy: 0.001)
    }

    func testRadiusFullIsPill() {
        XCTAssertEqual(CreoUITokens.radiusFull, 9999.0, accuracy: 0.001)
    }

    func testBrandPrimaryExists() {
        _ = Color.colorBrandPrimary
    }

    func testThemePresetsAreAllUnique() {
        XCTAssertEqual(CreoTheme.all.count, 12)
        XCTAssertEqual(Set(CreoTheme.all.map(\.id)).count, 12)
    }

    func testThemePresetLookupById() {
        XCTAssertEqual(CreoTheme.preset(id: "sora-light")?.id, "sora-light")
        XCTAssertNil(CreoTheme.preset(id: "no-such-theme"))
    }

    func testThemeFamilyResolvesLightDarkPair() {
        XCTAssertEqual(CreoThemeFamily.mint.dark.id, "mint-dark")
        XCTAssertEqual(CreoThemeFamily.mint.light.id, "mint-light")
        XCTAssertEqual(CreoThemeFamily.oldschool.light.id, "oldschool-light")
        XCTAssertEqual(CreoThemeFamily.tale.dark.id, "tale-dark")
        XCTAssertEqual(CreoThemeFamily.tale.light.id, "tale-light")
        XCTAssertEqual(CreoThemeFamily.ichimi.dark.id, "ichimi-dark")
        XCTAssertEqual(CreoThemeFamily.ichimi.light.id, "ichimi-light")
        XCTAssertEqual(CreoThemeFamily.allCases.count, 6)
    }

    func testMintDarkMatchesFlatTokens() {
        XCTAssertEqual(CreoTheme.mintDark.brandPrimary, Color.colorBrandPrimary)
        XCTAssertEqual(CreoTheme.mintDark.textPrimary, Color.colorTextPrimary)
        XCTAssertEqual(CreoTheme.mintDark.surfaceSurface, Color.colorSurfaceSurface)
        XCTAssertEqual(CreoTheme.mintDark.shadowBase, Color.colorShadowBase)
    }

    func testThemeIsCopyModifiable() {
        var custom = CreoTheme.mintDark
        custom.brandPrimary = Color(red: 1, green: 0, blue: 0)
        XCTAssertNotEqual(custom, CreoTheme.mintDark)
        XCTAssertEqual(CreoTheme.mintDark.brandPrimary, Color.colorBrandPrimary)
    }

    func testTextStylePresetsMatchTokens() {
        XCTAssertEqual(CreoTextStyle.body.size, CreoUITokens.typographyBodyDefault)
        XCTAssertEqual(CreoTextStyle.titlePage.size, CreoUITokens.typographyTitlePage)
        XCTAssertEqual(CreoTextStyle.bodyCaption.size, CreoUITokens.typographyBodyCaption)
        XCTAssertEqual(CreoTextStyle.body.weight, .regular)
        XCTAssertEqual(CreoTextStyle.titlePage.weight, .bold)
        XCTAssertEqual(CreoTextStyle.bodyEmphasis.weight, .semibold)
        XCTAssertEqual(CreoTextStyle.bodyEmphasis.size, CreoTextStyle.body.size)
    }

    func testFontWeightBridgeFromDTCGNumeric() {
        XCTAssertEqual(Font.Weight(creoWeight: 400), .regular)
        XCTAssertEqual(Font.Weight(creoWeight: 500), .medium)
        XCTAssertEqual(Font.Weight(creoWeight: 600), .semibold)
        XCTAssertEqual(Font.Weight(creoWeight: 700), .bold)
        XCTAssertEqual(Font.Weight(creoWeight: 449), .regular)
        XCTAssertEqual(Font.Weight(creoWeight: 450), .medium)
    }

    func testLineHeightConversionUsesFontMetrics() {
        let size: CGFloat = 16
        let system = CreoTextModifier.systemLineHeight(ofSize: size)
        XCTAssertGreaterThan(system, size)
        let spacing = max(0, CreoTextStyle.body.lineHeight * size - system)
        XCTAssertLessThan(spacing, size * (CreoTextStyle.body.lineHeight - 1))
    }
}
