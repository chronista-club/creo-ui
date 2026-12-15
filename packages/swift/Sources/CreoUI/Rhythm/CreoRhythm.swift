import SwiftUI

public struct CreoRhythm: Equatable, Sendable {
    public var bpm: Double
    public var enterBeats: Double
    public var exitBeats: Double

    public init(bpm: Double, enterBeats: Double, exitBeats: Double) {
        self.bpm = bpm
        self.enterBeats = enterBeats
        self.exitBeats = exitBeats
    }

    public static let presence = CreoRhythm(
        bpm: CreoUITokens.rhythmTempoBpm,
        enterBeats: CreoUITokens.rhythmPresenceEnterBeats,
        exitBeats: CreoUITokens.rhythmPresenceExitBeats
    )

    public static let interaction = CreoRhythm(
        bpm: CreoUITokens.rhythmTempoBpm,
        enterBeats: CreoUITokens.rhythmInteractionEnterBeats,
        exitBeats: CreoUITokens.rhythmInteractionExitBeats
    )

    public func duration(entering: Bool) -> Double {
        let tempo = bpm.isFinite ? max(10, bpm) : CreoUITokens.rhythmTempoBpm
        let beats = entering ? enterBeats : exitBeats
        return max(0.01, (beats.isFinite ? beats : 0) * 60 / tempo)
    }

    public static func smoothPresence(_ progress: Double) -> Double {
        let p = progress.isFinite ? min(1, max(0, progress)) : 0
        return p * p * (3 - 2 * p)
    }

    public func animation(entering: Bool = true, reduceMotion: Bool) -> Animation? {
        guard !reduceMotion else { return nil }
        return .timingCurve(1.0 / 3, 0, 2.0 / 3, 1, duration: duration(entering: entering))
    }
}
