import XCTest
import SwiftUI
@testable import CreoUI

final class CUPillGroupTests: XCTestCase {
    func testThreeBeatCursorDecayUsesBuiltInRhythmTempoToken() {
        let defaultDecay = CUPillGroupBehavior.cursorDecayDuration()
        // 3 * 60 / 82.7 = 2.17654...
        XCTAssertEqual(defaultDecay, (3.0 * 60.0) / CreoUITokens.rhythmTempoBpm, accuracy: 0.0001)
        XCTAssertEqual(CUPillGroupBehavior.cursorDecayDuration(bpm: 120.0, beats: 3.0), 1.5, accuracy: 0.0001)
        // Invalid BPM falls back safely to default 82.7 BPM
        XCTAssertEqual(
            CUPillGroupBehavior.cursorDecayDuration(bpm: 0, beats: 3.0),
            defaultDecay,
            accuracy: 0.0001
        )
    }

    func testCrossRailKeyboardNavigationSkipsDisabledAndWraps() {
        let rails: [CUPillGroupRail<String>] = [
            CUPillGroupRail(
                id: "flow",
                items: [
                    CUPillItem(id: "atlas", title: "Atlas", systemImage: "map"),
                    CUPillItem(id: "locked", title: "Locked", systemImage: "lock", isDisabled: true),
                    CUPillItem(id: "memory", title: "Memory", systemImage: "book"),
                ]
            ),
            CUPillGroupRail(
                id: "views",
                isSubtle: true,
                items: [
                    CUPillItem(id: "actions", title: "Actions", systemImage: "checklist"),
                    CUPillItem(id: "orbit", title: "Orbit", accessibilityTitle: "Orbit View", isDisabled: false),
                ]
            ),
        ]

        // Skips disabled "locked" inside rail 1
        XCTAssertEqual(
            CUPillGroupBehavior.nextEnabledID(in: rails, from: "atlas", delta: 1),
            "memory"
        )
        // Crosses seamlessly from rail 1 ("memory") into rail 2 ("actions")
        XCTAssertEqual(
            CUPillGroupBehavior.nextEnabledID(in: rails, from: "memory", delta: 1),
            "actions"
        )
        // Wraps around from end of rail 2 ("orbit") back to start of rail 1 ("atlas")
        XCTAssertEqual(
            CUPillGroupBehavior.nextEnabledID(in: rails, from: "orbit", delta: 1),
            "atlas"
        )
        // Reverse wrap
        XCTAssertEqual(
            CUPillGroupBehavior.nextEnabledID(in: rails, from: "atlas", delta: -1),
            "orbit"
        )
        // From nil selection
        XCTAssertEqual(
            CUPillGroupBehavior.nextEnabledID(in: rails, from: nil, delta: 1),
            "atlas"
        )
    }

    func testToggledSelectionHonorsAllowsDeselection() {
        XCTAssertEqual(
            CUPillGroupBehavior.toggledSelection(tapped: "stream", current: "stream", allowsDeselection: false),
            "stream"
        )
        XCTAssertNil(
            CUPillGroupBehavior.toggledSelection(tapped: "stream", current: "stream", allowsDeselection: true)
        )
        XCTAssertEqual(
            CUPillGroupBehavior.toggledSelection(tapped: "atlas", current: nil, allowsDeselection: true),
            "atlas"
        )
    }

    func testSizeMetricsProgressMonotonically() {
        let s = CUPillGroupMetrics.forSize(.s)
        let m = CUPillGroupMetrics.forSize(.m)
        let l = CUPillGroupMetrics.forSize(.l)

        XCTAssertLessThan(s.railHeight, m.railHeight)
        XCTAssertLessThan(m.railHeight, l.railHeight)
        XCTAssertEqual(m.railHeight, 32)
        XCTAssertEqual(m.itemHeight, 24)
    }

    func testSingleAndMultiRailViewInitializersCompileAndPreserveAccessibilityLabels() {
        let item = CUPillItem(id: "orbit", title: "Orbit", icon: .globe, accessibilityTitle: "Orbit (Constellation)")
        XCTAssertTrue(item.hasLeadingIcon)
        XCTAssertEqual(item.resolvedAccessibilityLabel, "Orbit (Constellation)")

        let single = CUPillGroup(
            items: [item, CUPillItem(id: "settings", title: "Settings", systemImage: "gearshape")],
            activeID: "orbit",
            tone: .brand,
            size: .m,
            labelDisplay: .activeOnly,
            allowsDeselection: true,
            onSelect: { _ in }
        )
        let multi = CUPillGroup(
            rails: [
                CUPillGroupRail(id: "flow", title: "Scene Flow", items: [item]),
                CUPillGroupRail(
                    id: "shortcuts",
                    title: "Shortcuts",
                    isSubtle: true,
                    items: [CUPillItem(id: "settings", title: "Settings")]
                ),
            ],
            activeID: nil,
            tone: .surface,
            size: .l,
            labelDisplay: .always,
            onSelect: { _ in }
        )
        XCTAssertNotNil(single)
        XCTAssertNotNil(multi)
    }

    func testActiveForegroundMeetsWcagContrastAcrossAllTwelveThemes() {
        let env = EnvironmentValues()
        let allThemes: [CreoTheme] = CreoThemeFamily.allCases.flatMap { [$0.dark, $0.light] }
        XCTAssertEqual(allThemes.count, 12)
        XCTAssertEqual(CUPillGroupBehavior.inkFlipDelaySeconds, 0.28 * 0.42, accuracy: 0.0001)

        for theme in allThemes {
            let brandFg = CUPillGroupBehavior.activeForegroundColor(tone: .brand, theme: theme, in: env)
            let brandRatio = CUPillGroupBehavior.contrastRatio(
                brandFg.resolve(in: env),
                theme.brandPrimary.resolve(in: env)
            )
            XCTAssertGreaterThanOrEqual(
                brandRatio,
                4.5,
                "Brand pill contrast fell below 4.5:1 for theme \(theme.id): \(brandRatio)"
            )

            let surfaceFg = CUPillGroupBehavior.activeForegroundColor(tone: .surface, theme: theme, in: env)
            let surfaceRatio = CUPillGroupBehavior.contrastRatio(
                surfaceFg.resolve(in: env),
                theme.surfaceSurface.resolve(in: env)
            )
            XCTAssertGreaterThanOrEqual(
                surfaceRatio,
                4.5,
                "Surface pill contrast fell below 4.5:1 for theme \(theme.id): \(surfaceRatio)"
            )
        }
    }

    func testKeyboardActivationArmsCursorWhilePointerTapSuppressesIt() {
        // Exact Synchro Glide curve `1 - (1 - t)^3.4` matches Web and GPUI
        XCTAssertEqual(CUPillGroupBehavior.easeOutGlide(0.0), 0.0, accuracy: 1e-9)
        XCTAssertEqual(CUPillGroupBehavior.easeOutGlide(1.0), 1.0, accuracy: 1e-9)
        XCTAssertEqual(CUPillGroupBehavior.easeOutGlide(0.5), 1.0 - pow(0.5, 3.4), accuracy: 1e-9)

        // Pointer tap / mouse click never arms the 3-beat keyboard cursor ring, even if focused
        XCTAssertFalse(
            CUPillGroupBehavior.shouldArmCursorOnButtonAction(
                isPointerEvent: true,
                isItemFocused: true,
                isFocusOnlyPlatform: false
            )
        )
        // Touch tap without focus does not arm the 3-beat cursor ring
        XCTAssertFalse(
            CUPillGroupBehavior.shouldArmCursorOnButtonAction(
                isPointerEvent: false,
                isItemFocused: false,
                isFocusOnlyPlatform: false
            )
        )
        // Focused keyboard Space / Return activation arms/re-triggers the 3-beat cursor ring
        XCTAssertTrue(
            CUPillGroupBehavior.shouldArmCursorOnButtonAction(
                isPointerEvent: false,
                isItemFocused: true,
                isFocusOnlyPlatform: false
            )
        )
        // Focus-only platform (tvOS remote select) always arms cursor ring
        XCTAssertTrue(
            CUPillGroupBehavior.shouldArmCursorOnButtonAction(
                isPointerEvent: false,
                isItemFocused: false,
                isFocusOnlyPlatform: true
            )
        )
    }
}
