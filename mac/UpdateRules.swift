// What counts as a version and as a request to update. Nothing here touches the Mac, so checks/updating.swift can try it.
import Foundation

/// "1.10.0"
struct Version: Comparable, CustomStringConvertible {
    let parts: [Int]

    init?(_ text: String) {
        let found = text.split(separator: ".", omittingEmptySubsequences: false)
        guard found.count == 3, found.allSatisfy({ (1...6).contains($0.utf8.count) && $0.utf8.allSatisfy((48...57).contains) })
        else { return nil }
        parts = found.compactMap { Int($0) }
    }

    /// Its first number went up, so it needs something from the owner.
    func isBig(after other: Version) -> Bool { parts[0] > other.parts[0] }
    var description: String { parts.map(String.init).joined(separator: ".") }
    static func < (one: Version, other: Version) -> Bool { one.parts.lexicographicallyPrecedes(other.parts) }
}

/// What the server leaves in `updates/ask/request`: exactly an id and a version, each on a line. It isn't trusted, and
/// all it can lead to is the project's newest release.
func readRequest(_ data: Data) -> (id: String, to: Version)? {
    guard data.count <= 100, let text = String(data: data, encoding: .utf8) else { return nil }
    let lines = text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
    guard lines.count == 3, lines[2].isEmpty, lines[0].utf8.count == 8,
        lines[0].utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }), let to = Version(lines[1])
    else { return nil }
    return (lines[0], to)
}

/// The sum in a file that `shasum` wrote, if it's for this one.
func readSum(_ text: String, for name: String) -> String? {
    let parts = text.split(whereSeparator: \.isWhitespace).map(String.init)
    guard parts.count == 2, parts[1] == name, parts[0].count == 64, parts[0].allSatisfy(\.isHexDigit) else { return nil }
    return parts[0].lowercased()
}

/// Why a release isn't installed, before anything is downloaded, or nil if it can be.
func refusal(from: Version?, to: Version, newest: Version?) -> String? {
    guard let from else { return "not-a-release" }
    guard let newest, newest >= to else { return "withdrawn" }
    if newest > to { return "not-newest" }
    if to <= from { return "not-a-successor" }
    return to.isBig(after: from) ? "big" : nil
}
