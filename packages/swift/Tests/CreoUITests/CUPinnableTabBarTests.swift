import XCTest
import SwiftUI
@testable import CreoUI

final class CUPinnableTabBarTests: XCTestCase {
    typealias State = CUPinnableTabState<String>

    /// 全遷移の後で守られるべき不変条件。
    private func assertInvariants(_ state: State, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(Set(state.pinnedIDs).count, state.pinnedIDs.count, "pinnedIDs に重複", file: file, line: line)
        if let preview = state.previewID {
            XCTAssertFalse(state.pinnedIDs.contains(preview), "previewID が pinnedIDs と重複", file: file, line: line)
        }
        if let active = state.activeID {
            XCTAssertTrue(state.orderedIDs.contains(active), "activeID が orderedIDs に無い", file: file, line: line)
        } else {
            XCTAssertTrue(state.orderedIDs.isEmpty, "タブがあるのに activeID が nil", file: file, line: line)
        }
    }

    // MARK: - 初期状態

    func testEmptyStateHasNoTabs() {
        let state = State()
        XCTAssertEqual(state.pinnedIDs, [])
        XCTAssertNil(state.previewID)
        XCTAssertNil(state.activeID)
        XCTAssertEqual(state.orderedIDs, [])
        assertInvariants(state)
    }

    // MARK: - focus（追従置換）

    func testFocusUnpinnedBecomesPreviewAndActive() {
        var state = State()
        state.focus("a")
        XCTAssertEqual(state.previewID, "a")
        XCTAssertEqual(state.activeID, "a")
        XCTAssertEqual(state.orderedIDs, ["a"])
        assertInvariants(state)
    }

    func testFocusAnotherUnpinnedReplacesPreview() {
        var state = State()
        state.focus("a")
        state.focus("b")
        XCTAssertEqual(state.previewID, "b")
        XCTAssertEqual(state.activeID, "b")
        XCTAssertEqual(state.orderedIDs, ["b"])
        assertInvariants(state)
    }

    func testFocusPinnedKeepsPreviewAndActivates() {
        var state = State()
        state.pin("a")
        state.focus("b")
        state.focus("a")
        XCTAssertEqual(state.previewID, "b")
        XCTAssertEqual(state.activeID, "a")
        XCTAssertEqual(state.orderedIDs, ["a", "b"])
        assertInvariants(state)
    }

    // MARK: - pin（昇格）

    func testPinPreviewPromotesAndClearsPreview() {
        var state = State()
        state.focus("a")
        state.pin("a")
        XCTAssertEqual(state.pinnedIDs, ["a"])
        XCTAssertNil(state.previewID)
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    func testPinNewIDAppendsAndActivatesKeepingPreview() {
        var state = State()
        state.focus("p")
        state.pin("x")
        XCTAssertEqual(state.pinnedIDs, ["x"])
        XCTAssertEqual(state.previewID, "p")
        XCTAssertEqual(state.activeID, "x")
        XCTAssertEqual(state.orderedIDs, ["x", "p"])
        assertInvariants(state)
    }

    func testPinAlreadyPinnedIsNoOp() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.pin("a")
        XCTAssertEqual(state.pinnedIDs, ["a", "b"])
        XCTAssertEqual(state.activeID, "b")
        assertInvariants(state)
    }

    func testPinAppendsInOrder() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.pin("c")
        XCTAssertEqual(state.pinnedIDs, ["a", "b", "c"])
        assertInvariants(state)
    }

    // MARK: - unpin（降格）

    func testUnpinActiveDemotesToPreview() {
        var state = State()
        state.pin("a")
        state.unpin("a")
        XCTAssertEqual(state.pinnedIDs, [])
        XCTAssertEqual(state.previewID, "a")
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    func testUnpinActiveReplacesExistingPreview() {
        var state = State()
        state.focus("p")
        state.pin("a")
        state.unpin("a")
        XCTAssertEqual(state.pinnedIDs, [])
        XCTAssertEqual(state.previewID, "a")
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    func testUnpinInactiveRemovesTabAndKeepsActive() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.focus("p")
        state.unpin("a")
        XCTAssertEqual(state.pinnedIDs, ["b"])
        XCTAssertEqual(state.previewID, "p")
        XCTAssertEqual(state.activeID, "p")
        assertInvariants(state)
    }

    func testUnpinUnknownIsNoOp() {
        var state = State()
        state.pin("a")
        let before = state
        state.unpin("zzz")
        XCTAssertEqual(state, before)
    }

    func testTogglePinRoundTrip() {
        var state = State()
        state.focus("a")
        state.togglePin("a")
        XCTAssertTrue(state.isPinned("a"))
        XCTAssertNil(state.previewID)
        state.togglePin("a")
        XCTAssertFalse(state.isPinned("a"))
        XCTAssertEqual(state.previewID, "a")
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    // MARK: - close（隣接フォールバック）

    func testCloseActiveMiddleFallsBackToRightNeighbor() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.pin("c")
        state.focus("b")
        state.close("b")
        XCTAssertEqual(state.pinnedIDs, ["a", "c"])
        XCTAssertEqual(state.activeID, "c")
        assertInvariants(state)
    }

    func testCloseActiveLastPinnedFallsBackToPreview() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.focus("p")
        state.focus("b")
        state.close("b")
        XCTAssertEqual(state.activeID, "p")
        assertInvariants(state)
    }

    func testCloseActivePreviewFallsBackToLeftNeighbor() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.focus("p")
        state.close("p")
        XCTAssertNil(state.previewID)
        XCTAssertEqual(state.activeID, "b")
        assertInvariants(state)
    }

    func testCloseInactiveKeepsActive() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.close("a")
        XCTAssertEqual(state.pinnedIDs, ["b"])
        XCTAssertEqual(state.activeID, "b")
        assertInvariants(state)
    }

    func testCloseLastTabLeavesEmpty() {
        var state = State()
        state.focus("a")
        state.close("a")
        XCTAssertEqual(state, State())
        assertInvariants(state)
    }

    func testCloseUnknownIsNoOp() {
        var state = State()
        state.pin("a")
        let before = state
        state.close("zzz")
        XCTAssertEqual(state, before)
    }

    // MARK: - prune（孤児掃除）

    func testPruneRemovesOrphansAndKeepsValidActive() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.pin("c")
        state.focus("p")
        state.focus("a")
        state.prune(keeping: ["a", "c"])
        XCTAssertEqual(state.pinnedIDs, ["a", "c"])
        XCTAssertNil(state.previewID)
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    func testPruneInvalidActiveFallsBackToNearestSurvivor() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.pin("c")
        state.focus("b")
        state.prune(keeping: ["a", "c"])
        XCTAssertEqual(state.activeID, "c")
        assertInvariants(state)
    }

    func testPruneInvalidActiveAtEndFallsBackToLastSurvivor() {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.focus("p")
        state.prune(keeping: ["a"])
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    func testPruneEverythingLeavesEmpty() {
        var state = State()
        state.pin("a")
        state.focus("p")
        state.prune(keeping: [])
        XCTAssertEqual(state, State())
    }

    // MARK: - ランダム操作列で不変条件が崩れない

    func testInvariantsHoldUnderDeterministicPseudoRandomOps() {
        var state = State()
        var seed: UInt64 = 0x5EED
        func next() -> UInt64 {
            seed = seed &* 6364136223846793005 &+ 1442695040888963407
            return seed >> 33
        }
        let ids = ["a", "b", "c", "d", "e"]
        for _ in 0..<2000 {
            let id = ids[Int(next() % UInt64(ids.count))]
            switch next() % 6 {
            case 0: state.focus(id)
            case 1: state.pin(id)
            case 2: state.unpin(id)
            case 3: state.togglePin(id)
            case 4: state.close(id)
            default: state.prune(keeping: Set(ids.filter { _ in next() % 4 != 0 }))
            }
            assertInvariants(state)
        }
    }

    // MARK: - Codable

    func testCodableRoundTrip() throws {
        var state = State()
        state.pin("a")
        state.pin("b")
        state.focus("p")
        let data = try JSONEncoder().encode(state)
        let decoded = try JSONDecoder().decode(State.self, from: data)
        XCTAssertEqual(decoded, state)
    }

    func testDecodingNormalizesBrokenInvariants() throws {
        let json = #"{"pinnedIDs":["a","b","a"],"previewID":"b","activeID":"zzz"}"#
        let decoded = try JSONDecoder().decode(State.self, from: Data(json.utf8))
        XCTAssertEqual(decoded.pinnedIDs, ["a", "b"])
        XCTAssertNil(decoded.previewID)
        XCTAssertNotNil(decoded.activeID)
        assertInvariants(decoded)
    }

    func testInitNormalizesInput() {
        let state = State(pinnedIDs: ["a", "a", "b"], previewID: "a", activeID: nil)
        XCTAssertEqual(state.pinnedIDs, ["a", "b"])
        XCTAssertNil(state.previewID)
        XCTAssertEqual(state.activeID, "a")
        assertInvariants(state)
    }

    // MARK: - View 初期化（全プラットフォームでコンパイルできること）

    @MainActor
    func testTabBarInitializers() {
        var state = State()
        state.pin("a")
        state.focus("p")
        let items = state.orderedIDs.map { id in
            CUPinnableTabItem(id: id, title: id.uppercased(), subtitle: "Kbd", systemImage: "pianokeys", isPinned: state.isPinned(id))
        }
        XCTAssertEqual(items.map(\.isPinned), [true, false])

        let plain = CUPinnableTabBar(
            items: items,
            activeID: state.activeID,
            onSelect: { _ in },
            onTogglePin: { _ in }
        )
        _ = plain

        let decorated = CUPinnableTabBar(
            items: items,
            activeID: state.activeID,
            rhythm: .presence,
            onSelect: { _ in },
            onTogglePin: { _ in },
            onClose: { _ in },
            leading: { Text("Focus") },
            trailing: { Image(systemName: "plus") }
        )
        _ = decorated

        let leadingOnly = CUPinnableTabBar(
            items: [CUPinnableTabItem<String>](),
            activeID: nil,
            onSelect: { _ in },
            onTogglePin: { _ in },
            leading: { Text("Focus") }
        )
        _ = leadingOnly
    }

    func testTabItemDefaults() {
        let item = CUPinnableTabItem(id: 1, title: "One", isPinned: false)
        XCTAssertNil(item.subtitle)
        XCTAssertNil(item.systemImage)
        XCTAssertEqual(item, CUPinnableTabItem(id: 1, title: "One", isPinned: false))
    }
}
