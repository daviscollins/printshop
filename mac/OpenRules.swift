// What a link may open, and nothing else. No windows here, so checks/opening.swift can try it.
import Foundation

let scheme = "printshop-helper"

struct Refusal: Error, Equatable {
    let message: String
    static let link = Refusal(message: "That link isn’t one printshop makes.")
    static let model = Refusal(message: "Only .3mf files can be opened.")
    static let outside = Refusal(message: "That file isn’t in the projects folder.")
    static let missing = Refusal(message: "That file isn’t in the projects folder any more. It may have been moved or renamed.")
}

/// The file a link asks for, as a path inside the projects folder.
func asked(_ link: URL) throws -> String {
    guard let parts = URLComponents(url: link, resolvingAgainstBaseURL: false),
        parts.scheme?.lowercased() == scheme, parts.host == "open",
        let path = parts.queryItems?.first(where: { $0.name == "path" })?.value
    else { throw Refusal.link }
    return path
}

/// Where that file is. Every link in the file system is followed first, so none leads out of the folder.
/// A file that's only in iCloud is found too.
func file(_ path: String, in folder: String) throws -> URL {
    let names = path.split(separator: "/", omittingEmptySubsequences: false)
    guard !path.isEmpty, !path.contains("\0"), !names.contains(where: { ["", ".", ".."].contains($0) })
    else { throw Refusal.outside }
    let isModel = { (url: URL) in url.pathExtension.lowercased() == "3mf" }
    let root = URL(fileURLWithPath: folder, isDirectory: true).resolvingSymlinksInPath()
    let plain = root.appendingPathComponent(path)
    guard isModel(plain) else { throw Refusal.model }
    // Older macOS keeps a file that's only in iCloud as ".name.icloud"
    let stub = plain.deletingLastPathComponent().appendingPathComponent(".\(plain.lastPathComponent).icloud")
    let isThere = FileManager.default.fileExists(atPath: plain.path)
    if !isThere && !FileManager.default.fileExists(atPath: stub.path) { throw Refusal.missing }
    let real = (isThere ? plain : stub).resolvingSymlinksInPath()
    guard real.pathComponents.starts(with: root.pathComponents) else { throw Refusal.outside }
    if !isThere { return plain }
    var isFolder: ObjCBool = false
    FileManager.default.fileExists(atPath: real.path, isDirectory: &isFolder)
    guard isModel(real), !isFolder.boolValue else { throw Refusal.model }
    return real
}
