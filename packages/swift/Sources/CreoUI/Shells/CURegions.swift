import Foundation

/// `center` を囲む 4 つの端領域 (Principal Layout `PL-2` 位置語彙 SSOT)。
/// 「sidebar」等の位置を持たない語は使わず、常に空間上の位置で呼ぶ。
public enum CUEdgeRegion: String, CaseIterable, Codable, Sendable {
    case leftEdge
    case rightEdge
    case upEdge
    case downEdge
}

/// 隣接 2 edge の積である四隅領域。
public enum CUCornerRegion: String, CaseIterable, Codable, Sendable {
    case cornerTL
    case cornerTR
    case cornerBL
    case cornerBR
}

/// Principal Layout の全領域 (`4 edge + 4 corner + center`)。
public enum CURegion: String, CaseIterable, Codable, Sendable {
    case leftEdge
    case rightEdge
    case upEdge
    case downEdge
    case cornerTL
    case cornerTR
    case cornerBL
    case cornerBR
    case center
}

/// `CURail` を配置できる横軸の両端領域 (`leftEdge` = 起点、`rightEdge` = ツール)。
public enum CURailRegion: String, CaseIterable, Codable, Sendable {
    case leftEdge
    case rightEdge

    public var edgeRegion: CUEdgeRegion {
        switch self {
        case .leftEdge: return .leftEdge
        case .rightEdge: return .rightEdge
        }
    }
}
