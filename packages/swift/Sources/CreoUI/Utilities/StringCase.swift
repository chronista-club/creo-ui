import Foundation

public extension String {
    /// Convert kebab-case / snake_case to Title Case while preserving acronyms (unlike `Foundation.capitalized`).
    var titleCased: String {
        components(separatedBy: CharacterSet(charactersIn: "-_"))
            .map { $0.isEmpty ? $0 : $0.prefix(1).uppercased() + $0.dropFirst() }
            .joined(separator: " ")
    }

    /// Truncate to the first `n` characters plus `ellipsis` when `count > n`.
    func head(_ n: Int, ellipsis: String = "…") -> String {
        if count <= n { return self }
        return String(prefix(n)) + ellipsis
    }

    /// Preserve any leading `prefix/` segment and truncate the tail after `/` to `tailLimit`.
    func smartHead(tailLimit: Int, ellipsis: String = "…") -> String {
        guard let slashIdx = firstIndex(of: "/") else {
            return head(tailLimit, ellipsis: ellipsis)
        }
        let prefix = String(self[...slashIdx])
        let tail = self[index(after: slashIdx)...]
        if tail.count <= tailLimit { return self }
        return prefix + String(tail.prefix(tailLimit)) + ellipsis
    }
}
