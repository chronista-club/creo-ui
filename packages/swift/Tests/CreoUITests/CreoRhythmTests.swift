import XCTest
@testable import CreoUI

final class CreoRhythmTests: XCTestCase {
    func testPresenceMatchesRhythmCoreBeatDurations() {
        let rhythm = CreoRhythm.presence
        XCTAssertEqual(rhythm.bpm, 82.7)
        XCTAssertEqual(rhythm.duration(entering: true), 3.25 * 60 / 82.7, accuracy: 1e-12)
        XCTAssertEqual(rhythm.duration(entering: false), 2.1 * 60 / 82.7, accuracy: 1e-12)
    }

    func testInteractionUsesHalfAndQuarterBeatsAndTracksTempo() {
        let rhythm = CreoRhythm.interaction
        XCTAssertEqual(rhythm.duration(entering: true), 0.5 * 60 / 82.7, accuracy: 1e-12)
        XCTAssertEqual(rhythm.duration(entering: false), 0.25 * 60 / 82.7, accuracy: 1e-12)
        let faster = CreoRhythm(bpm: rhythm.bpm * 2, enterBeats: rhythm.enterBeats, exitBeats: rhythm.exitBeats)
        XCTAssertEqual(faster.duration(entering: true) * 2, rhythm.duration(entering: true), accuracy: 1e-12)
    }

    func testSmoothPresenceMatchesReferenceSamplesAndIsMonotone() {
        let samples: [(Double, Double)] = [(-1, 0), (0, 0), (0.25, 0.15625), (0.5, 0.5), (0.75, 0.84375), (1, 1), (2, 1)]
        for (input, expected) in samples {
            XCTAssertEqual(CreoRhythm.smoothPresence(input), expected, accuracy: 1e-12)
        }
        var previous = 0.0
        for step in 0...100 {
            let value = CreoRhythm.smoothPresence(Double(step) / 100)
            XCTAssertGreaterThanOrEqual(value, previous)
            previous = value
        }
    }

    func testReducedMotionHasNoAnimation() {
        XCTAssertNil(CreoRhythm.interaction.animation(entering: true, reduceMotion: true))
        XCTAssertNil(CreoRhythm.presence.animation(entering: false, reduceMotion: true))
        XCTAssertNotNil(CreoRhythm.interaction.animation(entering: true, reduceMotion: false))
    }

    func testDurationUsesRhythmCoreLowerBounds() {
        let rhythm = CreoRhythm(bpm: 0, enterBeats: 0, exitBeats: -1)
        XCTAssertEqual(rhythm.duration(entering: true), 0.01)
        XCTAssertEqual(rhythm.duration(entering: false), 0.01)
    }
}
