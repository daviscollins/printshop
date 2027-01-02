// Installs the release that was asked for in the page, and puts the old one back if the new one doesn't start. It runs
// as a copy of the app of its own, without a window: `printshop-app --update`. What it answers, step by step, is in
// specs/012-in-app-updates/contracts/helper.md, the same as for the containers.
//
// In `updates`: `ask` and `status` are between it and the server. The server can't see the rest: `journal`, `next`, `before`.
import AppKit
import CryptoKit
import ServiceManagement

/// The login item that runs the server. macOS remembers the exact program it was turned on with, and refuses the one in a
/// replaced app. It looks again only after refusing twice, and then once the item has been off and on. See research.md, 17.
enum Login {
    static let service = SMAppService.agent(plistName: Install.agent)

    /// The version that answers on this Mac, "" if it doesn't say, or nil if nothing answers.
    static func answering() -> String? {
        let port = (try? String(contentsOf: Install.chosenPort, encoding: .utf8)).flatMap(Int.init) ?? Install.port
        var request = URLRequest(url: URL(string: "http://127.0.0.1:\(port)/api/state")!)
        request.timeoutInterval = 3
        let done = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var version: String?
        URLSession(configuration: .ephemeral).dataTask(with: request) { data, response, _ in
            if (response as? HTTPURLResponse)?.statusCode == 200, let data,
                let state = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
            {
                version = (state["update"] as? [String: Any])?["version"] as? String ?? ""
            }
            done.signal()
        }.resume()
        done.wait()
        return version
    }

    static func turnOff() {
        try? service.unregister()
        for _ in 0..<40 where answering() != nil { usleep(250_000) }
    }

    /// Off and on, in a way that also works when the app was replaced. Then it takes 12 seconds, as macOS waits 10 before a second try.
    static func restart() {
        func again() {
            try? service.unregister()
            try? service.register()
        }
        again()
        usleep(500_000)
        let kick = try? Process.run(
            URL(fileURLWithPath: "/bin/launchctl"),
            arguments: ["kickstart", "gui/\(getuid())/\(Install.agent.replacingOccurrences(of: ".plist", with: ""))"])
        kick?.waitUntilExit()
        usleep(700_000)
        again()
    }

    /// `printshop-app --renew`: off and on, and again if that didn't do it. Whether the server answers.
    static func renew() -> Bool {
        for patience in [15.0, 30.0] {
            restart()
            let end = Date().addingTimeInterval(patience)
            while Date() < end {
                if answering() != nil { return true }
                usleep(500_000)
            }
        }
        return false
    }
}

final class Updater {
    private struct Journal: Codable {
        var id = "", from = "", to = "", step = "", reason = ""
    }

    private static let journalFile = Install.updates.appendingPathComponent("journal")
    private let files = FileManager.default
    private let app = Bundle.main.bundleURL
    private let next = Install.updates.appendingPathComponent("next", isDirectory: true)
    private let before = Install.updates.appendingPathComponent("before", isDirectory: true)
    private let log = Install.updates.appendingPathComponent("update.log")
    private var journal = Journal()
    private var hadWindow = false
    private var waiting: URL { next.appendingPathComponent(app.lastPathComponent) }
    private var disk: URL { next.appendingPathComponent("disk") }

    /// Whether an update was begun and hasn't ended, running or cut off.
    static var isUnfinished: Bool { FileManager.default.fileExists(atPath: journalFile.path) }

    /// Starts one by itself, so that it outlives the server and the window.
    static func launch() {
        _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/open"), arguments: ["-n", "-g", Bundle.main.bundlePath, "--args", "--update"])
    }

    func run() {
        // One at a time. The lock goes with the program, however it ends
        let lock = open(Install.updates.appendingPathComponent("lock").path, O_CREAT | O_RDWR | O_CLOEXEC, 0o600)
        guard lock >= 0, flock(lock, LOCK_EX | LOCK_NB) == 0 else { return }
        let awake = ProcessInfo.processInfo.beginActivity(options: [.idleSystemSleepDisabled, .userInitiated], reason: "Updating")
        defer { ProcessInfo.processInfo.endActivity(awake) }
        if Self.isUnfinished { pickUp() }
        guard let (id, to) = takeRequest() else { return }
        update(id, to)
    }

    /// It's taken out of the server's reach before it's looked at. An old one is thrown away: nobody expects it any more.
    private func takeRequest() -> (id: String, to: Version)? {
        let taken = Install.updates.appendingPathComponent("request")
        try? files.removeItem(at: taken)
        guard rename(Install.updates.appendingPathComponent("ask/request").path, taken.path) == 0 else { return nil }
        defer { try? files.removeItem(at: taken) }
        let about = try? files.attributesOfItem(atPath: taken.path)
        guard about?[.type] as? FileAttributeType == .typeRegular, (about?[.size] as? Int ?? .max) <= 100,
            let made = about?[.modificationDate] as? Date, abs(made.timeIntervalSinceNow) < 120,
            let data = try? Data(contentsOf: taken)
        else { return nil }
        return readRequest(data)
    }

    // MARK: An update

    private func update(_ id: String, _ to: Version) {
        try? Data().write(to: log)
        let from = releaseVersion(of: app)
        journal = Journal(id: id, from: from?.description ?? "", to: to.description)

        step("checking")
        let base = Install.releases
        guard let sent = curl(["-m", "20", "-o", "/dev/null", "-w", "%{redirect_url}", "\(base)/latest"], limit: 30)
        else { return finish("refused", "offline") }
        let newest = sent.hasPrefix("\(base)/tag/v") ? Version(String(sent.dropFirst("\(base)/tag/v".count))) : nil
        if let why = refusal(from: from, to: to, newest: newest) { return finish("refused", why) }
        let projects = NSDictionary(contentsOf: Install.settings)?["folder"] as? String ?? ""
        if !projects.isEmpty, !files.fileExists(atPath: projects) { return finish("refused", "no-projects-folder") }

        let place = app.deletingLastPathComponent().path
        guard files.isWritableFile(atPath: app.path), files.isWritableFile(atPath: place) else { return finish("refused", "not-allowed") }

        step("downloading")
        let name = Install.name.replacingOccurrences(of: " ", with: "-") + ".dmg"
        let image = next.appendingPathComponent(name)
        clearNext()
        guard (try? files.createDirectory(at: next, withIntermediateDirectories: true)) != nil,
            let listed = curl(["-L", "-m", "60", "\(base)/download/v\(to)/\(name).sha256"], limit: 70),
            let sum = readSum(listed, for: name),
            curl(["-L", "-m", "900", "--speed-limit", "1000", "--speed-time", "60", "-o", image.path, "\(base)/download/v\(to)/\(name)"],
                limit: 920) != nil,
            let data = try? Data(contentsOf: image, options: .mappedIfSafe),
            SHA256.hash(data: data).map({ String(format: "%02x", $0) }).joined() == sum
        else { return finish("failed", "download") }

        step("preparing")
        guard unpack(image), isRight(waiting, to) else { return finish("failed", "build") }

        step("switching")
        closeWindows()
        Login.turnOff()
        guard copyData(), swap() else { return goBack("switch") }

        step("starting")
        guard renew(), Login.answering() == to.description else { return goBack("no-start") }
        step("installed")
        cleanUp()
    }

    private func unpack(_ image: URL) -> Bool {
        let found = disk.appendingPathComponent(app.lastPathComponent)
        defer { eject() }
        return tool("/usr/bin/hdiutil", ["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", disk.path, image.path], limit: 120) != nil
            && tool("/usr/bin/ditto", [found.path, waiting.path], limit: 300) != nil
    }

    private func eject() {
        if files.fileExists(atPath: disk.path) { _ = tool("/usr/bin/hdiutil", ["detach", "-force", disk.path], limit: 60) }
    }

    /// It's whole, it's this app, it's the version that was asked for, and this macOS can run it.
    private func isRight(_ new: URL, _ to: Version) -> Bool {
        guard tool("/usr/bin/codesign", ["--verify", "--deep", "--strict", new.path], limit: 120) != nil,
            let told = NSDictionary(contentsOf: new.appendingPathComponent("Contents/Info.plist")),
            told["CFBundleIdentifier"] as? String == Install.identifier,
            told["CFBundleShortVersionString"] as? String == to.description, releaseVersion(of: new) == to
        else { return false }
        let needed = (told["LSMinimumSystemVersion"] as? String ?? "0").split(separator: ".").compactMap { Int($0) }
        return ProcessInfo.processInfo.isOperatingSystemAtLeast(
            OperatingSystemVersion(
                majorVersion: needed.first ?? 0, minorVersion: needed.count > 1 ? needed[1] : 0,
                patchVersion: needed.count > 2 ? needed[2] : 0))
    }

    /// As the page that comes with it says, or nil if it isn't a release.
    private func releaseVersion(of app: URL) -> Version? {
        let file = app.appendingPathComponent("Contents/Resources/page/dist/version.json")
        guard let data = try? Data(contentsOf: file),
            let said = try? JSONSerialization.jsonObject(with: data) as? [String: Any], said["release"] as? Bool == true
        else { return nil }
        return (said["version"] as? String).flatMap(Version.init)
    }

    /// Everything but what's big and can be made again, or has copies already. It has secrets in it, so only the owner
    /// can open the copy.
    private func copyData() -> Bool {
        let format = DateFormatter()
        format.locale = Locale(identifier: "en_US_POSIX")
        format.dateFormat = "yyyyMMdd-HHmmss"
        let copy = before.appendingPathComponent("\(journal.from)-\(format.string(from: Date()))")
        do {
            try files.createDirectory(at: copy, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            for name in try files.contentsOfDirectory(atPath: Install.data.path) {
                if ["saves", "thumbs", "photos", "backups"].contains(name) || (name.hasPrefix(".") && name.hasSuffix(".tmp")) { continue }
                try files.copyItem(at: Install.data.appendingPathComponent(name), to: copy.appendingPathComponent(name))
            }
            return true
        } catch {
            write("copying the data: \(error)")
            return false
        }
    }

    /// The new app and the old one change places in one step, so there's always a whole one where it belongs.
    private func swap() -> Bool {
        if renamex_np(waiting.path, app.path, UInt32(RENAME_SWAP)) != 0 {
            write("swapping: \(String(cString: strerror(errno)))")
            return false
        }
        _ = tool(Install.register, ["-f", app.path], limit: 30)
        return true
    }

    /// Done by the app that's in place now: macOS only lets that one turn its login item on.
    private func renew() -> Bool {
        tool(app.appendingPathComponent("Contents/MacOS/printshop-app").path, ["--renew"], limit: 180) != nil
    }

    private func closeWindows() {
        let others = NSRunningApplication.runningApplications(withBundleIdentifier: Install.identifier)
            .filter { $0.processIdentifier != getpid() }
        hadWindow = !others.isEmpty
        others.forEach { $0.terminate() }
    }

    // MARK: Going back

    /// Can be done again from the start if it's cut off too.
    private func goBack(_ reason: String) {
        step("going-back", reason)
        let isOld = { [self] in releaseVersion(of: app)?.description == journal.from }
        if isOld() || (files.fileExists(atPath: waiting.path) && swap() && isOld()), renew() {
            cleanUp("put-back", reason)
        } else {
            finish("stuck", reason, keeping: true)
        }
    }

    /// An update that was cut off, by what it had got to.
    private func pickUp() {
        guard let data = try? Data(contentsOf: Self.journalFile), let noted = try? JSONDecoder().decode(Journal.self, from: data)
        else { return try! files.removeItem(at: Self.journalFile) }
        journal = noted
        write("cut off while \(noted.step)")
        switch noted.step {
        case "checking", "downloading", "preparing": finish("failed", "cut-off")
        case "installed": cleanUp()
        default: goBack(noted.reason.isEmpty ? "cut-off" : noted.reason)
        }
    }

    // MARK: What it keeps

    private func cleanUp(_ step: String = "installed", _ reason: String = "") {
        let copies = ((try? files.contentsOfDirectory(at: before, includingPropertiesForKeys: nil)) ?? [])
            .sorted { $0.lastPathComponent.suffix(15) > $1.lastPathComponent.suffix(15) }
        for old in copies.dropFirst(3) { try? files.removeItem(at: old) }
        finish(step, reason)
    }

    private func clearNext() {
        eject()
        if files.fileExists(atPath: waiting.path) { _ = tool(Install.register, ["-u", waiting.path], limit: 30) }
        try? files.removeItem(at: next)
    }

    /// Notes the step for itself, in case it's cut off, and for the page.
    private func step(_ name: String, _ reason: String = "") {
        (journal.step, journal.reason) = (name, reason)
        try? JSONEncoder().encode(journal).write(to: Self.journalFile, options: .atomic)
        tell()
        sync()
    }

    private func tell() {
        write("--- \(Date()) \(journal.step) \(journal.reason)")
        let said: [String: Any] = [
            "id": journal.id, "from": journal.from, "to": journal.to, "step": journal.step, "reason": journal.reason,
            "at": Int(Date().timeIntervalSince1970),
        ]
        try? JSONSerialization.data(withJSONObject: said)
            .write(to: Install.updates.appendingPathComponent("status/update.json"), options: .atomic)
    }

    /// `keeping` leaves both apps where they are, for whoever has to look.
    private func finish(_ step: String, _ reason: String = "", keeping: Bool = false) {
        (journal.step, journal.reason) = (step, reason)
        if !keeping { clearNext() }
        tell()
        try? files.removeItem(at: Self.journalFile)
        if hadWindow { _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/open"), arguments: [app.path]) }
    }

    // MARK: Other programs

    private func write(_ line: String) {
        guard let file = FileHandle(forWritingAtPath: log.path) else { return }
        defer { try? file.close() }
        _ = try? file.seekToEnd()
        try? file.write(contentsOf: Data((line + "\n").utf8))
    }

    private func curl(_ options: [String], limit: Double) -> String? {
        let kinds = Install.releases.hasPrefix("https:") ? "=https" : "=http" // only a test copy's are http
        return tool("/usr/bin/curl", ["-fsS", "--proto", kinds, "--proto-redir", kinds] + options, limit: limit)
    }

    /// What it printed, or nil if it failed or took too long.
    private func tool(_ path: String, _ options: [String], limit: Double) -> String? {
        let program = Process(), printed = Pipe(), ended = DispatchSemaphore(value: 0)
        program.executableURL = URL(fileURLWithPath: path)
        program.arguments = options
        program.standardInput = FileHandle.nullDevice
        program.standardOutput = printed
        program.standardError = FileHandle(forWritingAtPath: log.path).map { _ = try? $0.seekToEnd(); return $0 }
        program.terminationHandler = { _ in ended.signal() }
        do { try program.run() } catch {
            write("\(path): \(error)")
            return nil
        }
        nonisolated(unsafe) var output = Data()
        let read = DispatchGroup()
        DispatchQueue.global().async(group: read) { output = printed.fileHandleForReading.readDataToEndOfFile() }
        if ended.wait(timeout: .now() + limit) == .timedOut {
            write("took too long: \(path)")
            program.terminate()
            if ended.wait(timeout: .now() + 3) == .timedOut { kill(program.processIdentifier, SIGKILL) }
            return nil
        }
        _ = read.wait(timeout: .now() + 5)
        if program.terminationStatus != 0 { write("\(path) ended with \(program.terminationStatus)") }
        return program.terminationStatus == 0 ? String(decoding: output, as: UTF8.self) : nil
    }
}
