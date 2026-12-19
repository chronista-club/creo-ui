import Foundation

/// ピン留めタブ × N ＋ 未ピンの選択追従プレビュー × 1 の純粋な状態モデル。
///
/// VS Code / ブラウザのプレビュータブと同じ考え方で、`focus` は未ピンの ID を 1 枠だけの
/// `previewID` に置き換え、`pin` でその枠を固定タブへ昇格させる。
///
/// 不変条件（すべての遷移・`init`・デコードの後で成り立つ）:
/// - `pinnedIDs` は重複しない。
/// - `previewID` は `pinnedIDs` と重複しない。
/// - タブが 1 つ以上あれば `activeID` は `orderedIDs` のどれか、タブが無ければ `nil`。
public struct CUPinnableTabState<ID: Hashable & Codable & Sendable>: Codable, Equatable, Sendable {
    public private(set) var pinnedIDs: [ID]
    public private(set) var previewID: ID?
    public private(set) var activeID: ID?

    /// 表示順。ピン留めタブの後ろにプレビュー枠が 1 つ付く。
    public var orderedIDs: [ID] {
        pinnedIDs + (previewID.map { [$0] } ?? [])
    }

    /// 与えられた値を不変条件に合うよう正規化して作る（重複除去・プレビュー重複の破棄・`activeID` の補正）。
    public init(pinnedIDs: [ID] = [], previewID: ID? = nil, activeID: ID? = nil) {
        var seen = Set<ID>()
        self.pinnedIDs = pinnedIDs.filter { seen.insert($0).inserted }
        self.previewID = previewID.flatMap { seen.contains($0) ? nil : $0 }
        self.activeID = activeID
        if let activeID, orderedIDs.contains(activeID) { return }
        self.activeID = orderedIDs.first
    }

    private enum CodingKeys: String, CodingKey {
        case pinnedIDs, previewID, activeID
    }

    /// 永続化された値が壊れていても、不変条件を満たす形に正規化して読み込む。
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.init(
            pinnedIDs: try container.decodeIfPresent([ID].self, forKey: .pinnedIDs) ?? [],
            previewID: try container.decodeIfPresent(ID.self, forKey: .previewID),
            activeID: try container.decodeIfPresent(ID.self, forKey: .activeID)
        )
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(pinnedIDs, forKey: .pinnedIDs)
        try container.encodeIfPresent(previewID, forKey: .previewID)
        try container.encodeIfPresent(activeID, forKey: .activeID)
    }

    public func isPinned(_ id: ID) -> Bool {
        pinnedIDs.contains(id)
    }

    /// 選択に追従する。ピン留め済みならそのタブを表示し、未ピンならプレビュー枠を置き換える。
    public mutating func focus(_ id: ID) {
        if !isPinned(id) {
            previewID = id
        }
        activeID = id
    }

    /// ピン留めする。プレビュー枠の ID なら昇格させ、新規 ID なら末尾に追加して表示する。
    /// 既にピン留め済みなら何もしない。
    public mutating func pin(_ id: ID) {
        guard !isPinned(id) else { return }
        if previewID == id {
            previewID = nil
        }
        pinnedIDs.append(id)
        activeID = id
    }

    /// ピン留めを外す。表示中のタブならプレビュー枠へ降格させて表示を保つ
    /// （既存のプレビューは置き換わる）。表示中でなければタブごと消える。
    /// 完全に閉じたいときは `close(_:)` を使う。
    public mutating func unpin(_ id: ID) {
        guard let index = pinnedIDs.firstIndex(of: id) else { return }
        pinnedIDs.remove(at: index)
        if activeID == id {
            previewID = id
        }
    }

    public mutating func togglePin(_ id: ID) {
        if isPinned(id) {
            unpin(id)
        } else {
            pin(id)
        }
    }

    /// タブを閉じる。表示中だった場合は、同じ位置に詰めて来た右隣（無ければ左隣）を表示する。
    public mutating func close(_ id: ID) {
        guard orderedIDs.contains(id) else { return }
        let before = orderedIDs
        pinnedIDs.removeAll { $0 == id }
        if previewID == id {
            previewID = nil
        }
        repairActive(previousOrder: before)
    }

    /// `validIDs` に無いタブをまとめて取り除く（元データ側で消えた要素の掃除）。
    /// 表示中のタブが消えた場合は `close(_:)` と同じ規則で最寄りの残存タブを表示する。
    public mutating func prune(keeping validIDs: Set<ID>) {
        let before = orderedIDs
        pinnedIDs.removeAll { !validIDs.contains($0) }
        if let previewID, !validIDs.contains(previewID) {
            self.previewID = nil
        }
        repairActive(previousOrder: before)
    }

    /// `activeID` が消えていたら、消える前の位置に最も近い残存タブへ寄せる。
    /// 位置 = 元の並びで active より前に残ったタブの数（= 右隣が詰めて来る位置）。
    private mutating func repairActive(previousOrder: [ID]) {
        let current = orderedIDs
        if let activeID, current.contains(activeID) { return }
        guard !current.isEmpty else {
            activeID = nil
            return
        }
        let survivors = Set(current)
        let oldIndex = activeID.flatMap { previousOrder.firstIndex(of: $0) } ?? 0
        let survivorsBefore = previousOrder[..<oldIndex].filter { survivors.contains($0) }.count
        activeID = current[min(survivorsBefore, current.count - 1)]
    }
}
