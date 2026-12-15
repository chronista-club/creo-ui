import XCTest
import SwiftUI
@testable import CreoUI

final class CreoIconTests: XCTestCase {
    func testCatalogHasStableSemanticNamesAndNonemptyVectorPaths() {
        XCTAssertEqual(CreoIconName.allCases.count, 69)
        XCTAssertEqual(CreoIconName.search.rawValue, "search")
        XCTAssertEqual(CreoIconName.microphone.rawValue, "microphone")
        XCTAssertEqual(CreoIconName.stop.rawValue, "stop")
        for name in CreoIconName.allCases {
            XCTAssertFalse(name.path.isEmpty, name.rawValue)
            XCTAssertTrue(name.path.boundingRect.width > 0, name.rawValue)
            XCTAssertTrue(name.path.boundingRect.height > 0, name.rawValue)
        }
    }

    func testStopPreservesInnerSubpathHole() {
        let path = CreoIconName.stop.path
        XCTAssertTrue(path.contains(CGPoint(x: 48, y: 128)))
        XCTAssertFalse(path.contains(CGPoint(x: 128, y: 128)))
        XCTAssertFalse(path.contains(CGPoint(x: 24, y: 128)))
    }

    func testMicrophonePreservesDownwardStemAndInnerCutout() {
        let path = CreoIconName.microphone.path
        XCTAssertTrue(path.contains(CGPoint(x: 128, y: 232)))
        XCTAssertFalse(path.contains(CGPoint(x: 128, y: 8)))
        XCTAssertFalse(path.contains(CGPoint(x: 128, y: 96)))
        XCTAssertTrue(path.contains(CGPoint(x: 88, y: 96)))
    }

    func testSearchArcsPreserveCircularHoleAndHandle() {
        let path = CreoIconName.search.path
        XCTAssertFalse(path.contains(CGPoint(x: 112, y: 112)))
        XCTAssertTrue(path.contains(CGPoint(x: 32, y: 112)))
        XCTAssertTrue(path.contains(CGPoint(x: 210, y: 210)))
        XCTAssertFalse(path.contains(CGPoint(x: 210, y: 30)))
    }

    func testNonSquareFrameCentersWithoutStretching() {
        let shape = CreoIconShape(.stop)
        let square = shape.path(in: CGRect(x: 0, y: 0, width: 256, height: 256)).boundingRect
        let wide = shape.path(in: CGRect(x: 10, y: 20, width: 512, height: 256)).boundingRect
        XCTAssertEqual(wide.width, square.width, accuracy: 0.0001)
        XCTAssertEqual(wide.height, square.height, accuracy: 0.0001)
        XCTAssertEqual(wide.minX, square.minX + 138, accuracy: 0.0001)
        XCTAssertEqual(wide.minY, square.minY + 20, accuracy: 0.0001)
        let tall = shape.path(in: CGRect(x: 0, y: 0, width: 128, height: 256)).boundingRect
        XCTAssertEqual(tall.width, square.width / 2, accuracy: 0.0001)
        XCTAssertEqual(tall.minY, square.minY / 2 + 64, accuracy: 0.0001)
    }
}
