// printshop-agent: started at login by macOS. It runs the server inside its fence and announces its name at home, and
// ends when the server does, so that macOS starts both again.
import Foundation

/// A string as the fence's language writes it.
func quoted(_ text: String) -> String {
    "\"" + text.replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "\"", with: "\\\"") + "\""
}

/// Where something really is, with every link followed. The fence goes by that. (`resolvingSymlinksInPath` leaves out
/// "/private".)
func real(_ path: String) -> String {
    guard let found = realpath(path, nil) else { return path }
    defer { free(found) }
    return String(cString: found)
}

/// What the server may do. Of the owner's files it gets the library, the projects folder, where it asks for an update,
/// and the cache that macOS's text reading keeps under the app's identifier. It can't write anywhere else, such as in the
/// app or its settings. It connects out only to ports 443 and 8883, and starts nothing but the reader of orders, also not
/// by asking macOS to.
func fence(app: String, server: String, reader: String, own: [String], status: String, releases: String?) -> String {
    let own = own.map { "(subpath \(quoted($0)))" }.joined(separator: " ")
    // Only a test copy's releases are on this Mac
    let more = releases.flatMap { URL(string: $0)?.port }.map { "(allow network-outbound (remote tcp \"localhost:\($0)\"))" }
    return """
    (version 1)
    (allow default)
    (deny file-read* (subpath "/Users") (subpath "/Volumes") (subpath "/private/tmp") (subpath "/private/var/folders")
        (subpath "/opt") (subpath "/usr/local") (subpath "/Library/Application Support"))
    (deny file-write*)
    (allow file-write* (subpath "/dev"))
    (allow file-read-metadata)
    (allow file-read* (subpath \(quoted(app))) (subpath \(quoted(status))))
    (allow file-read* file-write* \(own))
    (deny network-outbound)
    (allow network-outbound (remote tcp "*:443") (remote tcp "*:8883") (literal "/private/var/run/mDNSResponder"))
    (deny process-exec*)
    (allow process-exec* (literal \(quoted(server))) (literal \(quoted(reader))))
    (deny lsopen)
    (deny appleevent-send)
    \(more ?? "")
    """
}

func isFree(_ port: Int) -> Bool {
    let socket = Darwin.socket(AF_INET, SOCK_STREAM, 0)
    defer { close(socket) }
    var yes: Int32 = 1
    setsockopt(socket, SOL_SOCKET, SO_REUSEADDR, &yes, 4)
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = UInt16(port).bigEndian
    return withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { Darwin.bind(socket, $0, 16) == 0 }
    }
}

/// This Mac's address at home, if it has one.
func homeAddress() -> String? {
    var first: UnsafeMutablePointer<ifaddrs>?
    guard getifaddrs(&first) == 0 else { return nil }
    defer { freeifaddrs(first) }
    for entry in sequence(first: first, next: { $0?.pointee.ifa_next }).compactMap({ $0?.pointee }) {
        guard let address = entry.ifa_addr, address.pointee.sa_family == sa_family_t(AF_INET),
            String(cString: entry.ifa_name).hasPrefix("en")
        else { continue }
        var text = [CChar](repeating: 0, count: Int(NI_MAXHOST))
        if getnameinfo(address, 16, &text, socklen_t(text.count), nil, 0, NI_NUMERICHOST) == 0 {
            let found = String(cString: text)
            if !found.hasPrefix("169.254.") { return found }
        }
    }
    return nil
}

/// `<host>.local` on the home network, for as long as this program runs. macOS lets its own `dns-sd` announce it without the
/// permission that this program would have to ask for. A shell around it ends it when this program is gone, however that ends.
final class Announcement: @unchecked Sendable {
    private let host: String, port: Int
    private var address = "", running: Process?

    init(host: String, port: Int) { (self.host, self.port) = (host, port) }

    /// Follows this Mac's address, which the router may change.
    func keep() {
        let now = homeAddress() ?? ""
        if now == address, now.isEmpty || running?.isRunning == true { return }
        running?.terminate()
        (running, address) = (nil, now)
        guard !now.isEmpty else { return }
        let script = """
            parent=$1; shift; /usr/bin/dns-sd "$@" >/dev/null 2>&1 & own=$!; trap 'kill $own; exit' TERM
            while kill -0 "$parent" && kill -0 $own; do sleep 1 & wait $!; done 2>/dev/null; kill $own
            """
        let shell = Process()
        shell.executableURL = URL(fileURLWithPath: "/bin/sh")
        shell.arguments = ["-c", script, "sh", "\(getpid())", "-P", host, "_http._tcp", "local", "\(port)", "\(host).local", now]
        try? shell.run()
        running = shell
    }
}

/// What the server says, for when something has to be found out. It's kept to about 2 MB.
final class Log: @unchecked Sendable {
    let file: FileHandle
    private let folder: URL

    init(_ folder: URL) {
        self.folder = folder
        let place = open(folder.appendingPathComponent("printshop.log").path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0o600)
        file = place < 0 ? .nullDevice : FileHandle(fileDescriptor: place, closeOnDealloc: false)
    }

    /// The server goes on writing to the same file, so that's emptied and not replaced.
    func keepShort() {
        guard let length = try? file.offset(), length > 1 << 20 || lseek(file.fileDescriptor, 0, SEEK_END) > 1 << 20 else { return }
        let (now, old) = (folder.appendingPathComponent("printshop.log"), folder.appendingPathComponent("printshop.old.log"))
        try? FileManager.default.removeItem(at: old)
        try? FileManager.default.copyItem(at: now, to: old)
        try? file.truncate(atOffset: 0)
    }
}

@main
struct Agent {
    static func main() throws {
        let files = FileManager.default
        // The app's own name and identifier: this program sits inside it
        let app = URL(fileURLWithPath: Bundle.main.executablePath ?? CommandLine.arguments[0])
            .resolvingSymlinksInPath().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        guard let told = NSDictionary(contentsOf: app.appendingPathComponent("Contents/Info.plist")),
            let name = told["CFBundleName"] as? String
        else { exit(1) }
        let host = told["PrintshopHost"] as? String ?? "printshop"
        let wanted = Int(told["PrintshopPort"] as? String ?? "") ?? 80
        let folder = files.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support/\(name)")
        guard let settings = NSDictionary(contentsOf: folder.appendingPathComponent("settings.plist")) else { exit(1) }
        let projects = (settings["folder"] as? String).map { real($0) }
        let data = folder.appendingPathComponent("data")
        let updates = folder.appendingPathComponent("updates")
        let (ask, status) = (updates.appendingPathComponent("ask"), updates.appendingPathComponent("status"))
        let temporary = folder.appendingPathComponent("tmp")
        for place in [data, ask, status, temporary] { try files.createDirectory(at: place, withIntermediateDirectories: true) }

        guard let identifier = told["CFBundleIdentifier"] as? String else { exit(1) }
        let cache = files.homeDirectoryForCurrentUser.appendingPathComponent("Library/Caches/\(identifier)")
        try files.createDirectory(at: cache, withIntermediateDirectories: true)

        // One that an earlier agent left behind ends by itself within a second or two
        for _ in 0..<12 where !isFree(wanted) { usleep(250_000) }
        let port = isFree(wanted) ? wanted : 8765
        try "\(port)".write(to: folder.appendingPathComponent("port"), atomically: true, encoding: .utf8)
        let programs = app.appendingPathComponent("Contents/MacOS")
        let server = programs.appendingPathComponent("printshop-server").path
        let profile = fence(
            app: app.path, server: server, reader: programs.appendingPathComponent("printshop-read").path,
            own: [data, ask, temporary, cache].map { real($0.path) } + [projects].compactMap { $0 },
            status: real(status.path), releases: told["PrintshopReleases"] as? String)

        let running = Process()
        running.executableURL = URL(fileURLWithPath: "/usr/bin/sandbox-exec")
        running.arguments = ["-p", profile, server, "serve"]
        var environment = [
            "APP_DIR": app.appendingPathComponent("Contents/Resources/page").path, "DATA_DIR": data.path,
            "UPDATES_DIR": updates.path, "UPDATES": "1", "MAC_APP": "1", "PORT": "\(port)", "PATH": programs.path, "HOME_ONLY": "1",
            "HOSTS": "\(host).local,localhost,127.0.0.1", "TMPDIR": temporary.path,
        ]
        if let api = told["PrintshopReleasesAPI"] as? String { environment["RELEASES_API"] = api }
        if let projects {
            environment["PRINTS_ON"] = "1"
            environment["PRINTS_DIR"] = projects
        }
        running.environment = environment
        let log = Log(folder)
        (running.standardOutput, running.standardError) = (log.file, log.file)
        try running.run()

        let announced = Announcement(host: host, port: port)

        // The server stopped by itself
        running.terminationHandler = { ended in
            let status = ended.terminationStatus
            DispatchQueue.main.async {
                exit(status == 0 ? 1 : status)
            }
        }

        // macOS ends this program to stop printshop. The server goes with it
        var stops: [DispatchSourceSignal] = []
        for number in [SIGTERM, SIGINT] {
            signal(number, SIG_IGN)
            let source = DispatchSource.makeSignalSource(signal: number, queue: .main)
            source.setEventHandler {
                running.terminationHandler = nil
                running.terminate()
                running.waitUntilExit()
                exit(0)
            }
            source.resume()
            stops.append(source)
        }
        // An update that's asked for, or one that was cut off, is done by a copy of the app that outlives this
        func update() {
            _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/open"), arguments: ["-n", "-g", app.path, "--args", "--update"])
        }
        let request = ask.appendingPathComponent("request").path
        let folderOfRequests = open(ask.path, O_EVTONLY)
        let asked = DispatchSource.makeFileSystemObjectSource(fileDescriptor: folderOfRequests, eventMask: .write, queue: .main)
        asked.setEventHandler { if files.fileExists(atPath: request) { update() } }
        asked.resume()
        if files.fileExists(atPath: updates.appendingPathComponent("journal").path) { update() }

        announced.keep()
        let every = Timer.scheduledTimer(withTimeInterval: 60, repeats: true) { _ in
            announced.keep()
            log.keepShort()
        }
        withExtendedLifetime((stops, asked, every)) { RunLoop.main.run() }
    }
}
