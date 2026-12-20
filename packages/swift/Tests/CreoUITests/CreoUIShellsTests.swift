import XCTest
import SwiftUI
@testable import CreoUI

final class CreoUIShellsTests: XCTestCase {
    private func makeRail(
        _ id: String,
        route: String,
        order: Int,
        anchor: CURailAnchor = .top,
        hasPeek: Bool = true
    ) -> CURailDef {
        CURailDef(
            id: id,
            systemImage: "circle",
            labelKey: "leftEdge.rail.\(id)",
            route: route,
            order: order,
            anchor: anchor,
            peek: hasPeek ? { AnyView(Text(id)) } : nil
        )
    }

    // MARK: - selectRailId (Web railRegistry.test.ts 11 contract cases parity)

    func testSelectRailIdExactMatch() {
        let registry = [
            makeRail("memory", route: "/memories", order: 0),
            makeRail("atlas", route: "/atlas", order: 1),
            makeRail("views", route: "/views", order: 2),
        ]
        XCTAssertEqual(selectRailId(pathname: "/atlas", registry: registry), "atlas")
    }

    func testSelectRailIdSubPathMatchesParent() {
        let registry = [
            makeRail("memory", route: "/memories", order: 0),
            makeRail("atlas", route: "/atlas", order: 1),
        ]
        XCTAssertEqual(selectRailId(pathname: "/memories/mem_xyz", registry: registry), "memory")
    }

    func testSelectRailIdReturnsNilWhenUnmatched() {
        let registry = [
            makeRail("memory", route: "/memories", order: 0),
            makeRail("atlas", route: "/atlas", order: 1),
        ]
        XCTAssertNil(selectRailId(pathname: "/settings", registry: registry))
    }

    func testSelectRailIdEmptyRegistryReturnsNil() {
        XCTAssertNil(selectRailId(pathname: "/memories", registry: []))
    }

    func testSelectRailIdLongestPrefixWins() {
        let nested = [
            makeRail("a", route: "/a", order: 0),
            makeRail("ab", route: "/a/b", order: 1),
        ]
        XCTAssertEqual(selectRailId(pathname: "/a/b/c", registry: nested), "ab")
        XCTAssertEqual(selectRailId(pathname: "/a/x", registry: nested), "a")
    }

    func testSelectRailIdRespectsSegmentBoundary() {
        let registry = [
            makeRail("atlas", route: "/atlas", order: 1),
        ]
        XCTAssertNil(selectRailId(pathname: "/atlasation", registry: registry))
    }

    func testCuRailsByOrderSortsNonDestructively() {
        let orig = [
            makeRail("c", route: "/c", order: 2),
            makeRail("a", route: "/a", order: 0),
            makeRail("b", route: "/b", order: 1),
        ]
        let sorted = cuRailsByOrder(orig)
        XCTAssertEqual(sorted.map(\.id), ["a", "b", "c"])
        XCTAssertEqual(orig.map(\.id), ["c", "a", "b"])
    }

    func testCuRailByIdLookup() {
        let registry = [
            makeRail("memory", route: "/memories", order: 0),
            makeRail("atlas", route: "/atlas", order: 1),
        ]
        XCTAssertEqual(cuRailById(registry, id: "atlas")?.id, "atlas")
        XCTAssertNil(cuRailById(registry, id: "nope"))
        XCTAssertNil(cuRailById(registry, id: nil))
    }

    // MARK: - Principal Layout Regions & Peek Expansion Rules

    func testRegionsMatchPrincipalLayoutVocabulary() {
        XCTAssertEqual(
            Set(CUEdgeRegion.allCases.map(\.rawValue)),
            ["leftEdge", "rightEdge", "upEdge", "downEdge"]
        )
        XCTAssertEqual(
            Set(CURailRegion.allCases.map(\.rawValue)),
            ["leftEdge", "rightEdge"]
        )
        XCTAssertTrue(CURegion.allCases.map(\.rawValue).contains("center"))
    }

    func testCurailExpansionDependsOnPeekOpenAndPeekPresence() {
        let registry = [
            makeRail("play", route: "/play", order: 0, hasPeek: false),
            makeRail("catalog", route: "/catalog", order: 1, hasPeek: true),
        ]
        // peek を持たないステージ直行 Rail は選択されても空ドロワーを開かない
        XCTAssertFalse(CURailState.isExpanded(pathname: "/play", registry: registry, peekOpen: true))
        // peek を持つ Rail は peekOpen=true なら開く、peekOpen=false なら畳む
        XCTAssertTrue(CURailState.isExpanded(pathname: "/catalog", registry: registry, peekOpen: true))
        XCTAssertFalse(CURailState.isExpanded(pathname: "/catalog", registry: registry, peekOpen: false))
        XCTAssertFalse(CURailState.isExpanded(pathname: "/unknown", registry: registry, peekOpen: true))
    }

    // MARK: - CURail ホバー即応ピルラベル (CURailHoverCallout)

    func testHoverCalloutVisibleOnlyWhenEnabledHoveredAndLabeled() {
        XCTAssertTrue(CURailHoverCallout.isVisible(showsHoverLabel: true, isHovered: true, label: "Inspector"))
        // ホバーしていなければ出さない
        XCTAssertFalse(CURailHoverCallout.isVisible(showsHoverLabel: true, isHovered: false, label: "Inspector"))
        // opt-out (showsHoverLabel == false) なら出さない
        XCTAssertFalse(CURailHoverCallout.isVisible(showsHoverLabel: false, isHovered: true, label: "Inspector"))
        // 空ラベルなら空のピルを出さない
        XCTAssertFalse(CURailHoverCallout.isVisible(showsHoverLabel: true, isHovered: true, label: ""))
    }

    func testHoverCalloutExpandsTowardCenter() {
        // leftEdge の Rail は右 (trailing) へ、rightEdge の Rail は左 (leading) へ飛び出す
        XCTAssertEqual(CURailHoverCallout.expansionEdge(for: .leftEdge), .trailing)
        XCTAssertEqual(CURailHoverCallout.expansionEdge(for: .rightEdge), .leading)
    }

    func testHoverCalloutClearsColumnEdge() {
        // 48pt 列 / 40pt アイコン: アイコン端から列端まで 4pt + 外側の余白 spacingXs(4pt)
        XCTAssertEqual(
            CURailHoverCallout.gap(columnWidth: 48, iconSide: 40),
            4 + CreoUITokens.spacingXs
        )
        // 列がアイコンより狭くても負の間隔にはしない
        XCTAssertEqual(
            CURailHoverCallout.gap(columnWidth: 32, iconSide: 40),
            CreoUITokens.spacingXs
        )
    }

    func testHoverCalloutSuppressesDelayedSystemTooltip() {
        // ピルを出す設定なら 1.5 秒遅れの OS ツールチップと二重にならないよう help は空にする
        XCTAssertEqual(CURailHoverCallout.helpText(showsHoverLabel: true, label: "Inspector"), "")
        // opt-out 時は従来どおり OS ツールチップに委ねる
        XCTAssertEqual(CURailHoverCallout.helpText(showsHoverLabel: false, label: "Inspector"), "Inspector")
    }

    @MainActor
    func testRailWithHoverLabelOptOutStillConstructs() {
        let rails = [makeRail("inspector", route: "/inspector", order: 0)]
        let rail = CURail(
            registry: rails,
            pathname: "/inspector",
            onNavigate: { _ in },
            region: .rightEdge,
            showsHoverLabel: false
        )
        .creoTheme(.soraDark)
        let renderer = ImageRenderer(content: rail.frame(width: 320, height: 400))
        XCTAssertNotNil(renderer.cgImage)
    }

    // MARK: - 4兄弟共有 3時間視点レンズ (CUStageLens: Compose -> Perform -> Produce)

    func testStageLensTriadAndPerformanceLock() {
        XCTAssertEqual(CUStageLens.allCases, [.compose, .perform, .produce])
        XCTAssertEqual(CUStageLens.compose.defaultTitle, "Compose")
        XCTAssertEqual(CUStageLens.perform.defaultTitle, "Perform")
        XCTAssertEqual(CUStageLens.produce.defaultTitle, "Produce")
        // 7文字 × 3 の視覚リズム不変条件
        XCTAssertTrue(CUStageLens.allCases.allSatisfy { $0.defaultTitle.count == 7 })
        XCTAssertFalse(CUStageLens.compose.isPerformanceLocked)
        XCTAssertTrue(CUStageLens.perform.isPerformanceLocked)
        XCTAssertFalse(CUStageLens.produce.isPerformanceLocked)
    }

    @MainActor
    func testEdgeShellAndRailViewsConstructAcrossPlatforms() {
        let rails = [makeRail("inspector", route: "/inspector", order: 0)]
        let shell = CUEdgeShell {
            Text("Center Stage")
        } upEdge: {
            CUStageLensPicker(selection: .constant(.compose))
        } leftEdge: {
            CURail(
                registry: rails,
                pathname: "/inspector",
                onNavigate: { _ in },
                region: .leftEdge
            )
        } rightEdge: {
            CURail(
                registry: rails,
                pathname: "/inspector",
                onNavigate: { _ in },
                region: .rightEdge,
                peekWidth: 280
            )
        } downEdge: {
            Text("Bottom Dock")
        }
        .creoTheme(.soraDark)

        let renderer = ImageRenderer(content: shell.frame(width: 960, height: 600))
        XCTAssertNotNil(renderer.cgImage)
    }
}
