// What this copy of the app is called and where it keeps things. A test copy has names of its own, so that it can't get
// in the way of a printshop that's in use.
import Foundation

enum Install {
    private static func told(_ key: String) -> String? { Bundle.main.object(forInfoDictionaryKey: key) as? String }

    static let name = told("CFBundleName") ?? "printshop"
    static let identifier = Bundle.main.bundleIdentifier ?? "local.printshop"
    /// `<this>.local` is announced on the home network.
    static let host = told("PrintshopHost") ?? "printshop"
    static let port = Int(told("PrintshopPort") ?? "") ?? 80
    static let agent = "\(identifier).agent.plist"

    /// printshop's one folder: the library in `data`, and what the owner chose.
    static let folder = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Library/Application Support/\(name)", isDirectory: true)
    static let settings = folder.appendingPathComponent("settings.plist")
    static let data = folder.appendingPathComponent("data", isDirectory: true)
    static let updates = folder.appendingPathComponent("updates", isDirectory: true)
    /// What the server says, and the same from before that got long.
    static let log = folder.appendingPathComponent("printshop.log")
    static let olderLog = folder.appendingPathComponent("printshop.old.log")
    static let temporary = folder.appendingPathComponent("tmp", isDirectory: true)
    /// The port the server got, which isn't `port` if something else has that one.
    static let chosenPort = folder.appendingPathComponent("port")

    /// Where releases are downloaded from. A test copy has a made-up place.
    static let releases = told("PrintshopReleases") ?? "https://github.com/daviscollins/printshop/releases"
    static let register =
        "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"

    /// A test copy is told of a made-up one, so that the owner's is never offered to it.
    static let usualProjects = told("PrintshopProjects") ?? FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Library/Mobile Documents/com~apple~CloudDocs/3D Prints").path

    static func address(port: Int) -> String { port == 80 ? "http://localhost" : "http://localhost:\(port)" }
}
