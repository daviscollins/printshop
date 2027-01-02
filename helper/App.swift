// A small app that opens a project's own file in Bambu Studio when printshop's page asks for it. Opened by itself, it
// shows one window. It uses no network, writes no file, and quits as soon as it's done.
import AppKit

/// What the installer was told, kept inside the app.
struct Config {
    let folder: String
    let address: String

    static func read() -> Config? {
        guard let url = Bundle.main.url(forResource: "config", withExtension: "plist"),
            let values = NSDictionary(contentsOf: url),
            let folder = values["folder"] as? String, let address = values["address"] as? String
        else { return nil }
        return Config(folder: folder, address: address)
    }

    /// printshop's page, which keeps in the browser whether the helper is there.
    func page(helper: Bool) -> URL? { URL(string: "\(address)/#helper=\(helper ? "on" : "off")") }
}

@MainActor
func say(_ title: String, _ text: String) {
    NSApp.activate(ignoringOtherApps: true)
    let alert = NSAlert()
    (alert.messageText, alert.informativeText) = (title, text)
    alert.runModal()
}

@MainActor
final class Helper: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private let config = Config.read()
    private var wasAsked = false
    private var window: NSWindow?

    func application(_ application: NSApplication, open urls: [URL]) {
        wasAsked = true
        Task {
            if let link = urls.first { await open(link) }
            if window == nil { NSApp.terminate(nil) }
        }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        if !wasAsked { show() }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { window != nil }

    // MARK: Opening

    private func open(_ link: URL) async {
        do {
            guard let config else { return say("The helper isn’t set up", "Install it again from printshop’s Settings.") }
            let model = try file(try asked(link), in: config.folder)
            guard try await fetch(model) else { return }
            // Asked again, now that the file is here
            let real = try file(try asked(link), in: config.folder)
            guard let studio = bambuStudio() else {
                return say("Bambu Studio wasn’t found", "Put it in your Applications folder and try again.")
            }
            try await NSWorkspace.shared.open([real], withApplicationAt: studio, configuration: .init())
        } catch let refusal as Refusal {
            say("That wasn’t opened", refusal.message)
        } catch {
            say("That wasn’t opened", error.localizedDescription)
        }
    }

    private func bambuStudio() -> URL? {
        if let known = NSWorkspace.shared.urlForApplication(withBundleIdentifier: "com.bambulab.bambu-studio") {
            return known
        }
        let places = ["/Applications", NSHomeDirectory() + "/Applications"]
        return places.map { URL(fileURLWithPath: $0 + "/BambuStudio.app") }
            .first { FileManager.default.fileExists(atPath: $0.path) }
    }

    /// Gets a file that's only in iCloud, with a window that can be canceled. False if it was.
    private func fetch(_ model: URL) async throws -> Bool {
        func isHere() -> Bool {
            var url = model
            url.removeAllCachedResourceValues()
            let status = try? url.resourceValues(forKeys: [.ubiquitousItemDownloadingStatusKey])
            if let status = status?.ubiquitousItemDownloadingStatus { return status == .current }
            return FileManager.default.fileExists(atPath: url.path)
        }
        if isHere() { return true }
        try FileManager.default.startDownloadingUbiquitousItem(at: model)
        let alert = NSAlert()
        alert.messageText = "Getting \(model.lastPathComponent) from iCloud"
        alert.addButton(withTitle: "Cancel")
        var arrived = false
        let watching = Timer(timeInterval: 0.5, repeats: true) { _ in
            MainActor.assumeIsolated {
                if isHere() {
                    arrived = true
                    NSApp.stopModal()
                }
            }
        }
        RunLoop.main.add(watching, forMode: .modalPanel)
        defer { watching.invalidate() }
        NSApp.activate(ignoringOtherApps: true)
        alert.runModal()
        return arrived
    }

    // MARK: The window

    private func show() {
        let folder = config?.folder ?? "Not set up"
        let label = NSTextField(labelWithString: "Projects folder")
        label.font = .systemFont(ofSize: NSFont.smallSystemFontSize)
        label.textColor = .secondaryLabelColor
        // as Finder names it: "iCloud Drive › 3D Prints"
        let names = FileManager.default.componentsToDisplay(forPath: folder)
        let path = NSTextField(wrappingLabelWithString: names?.suffix(2).joined(separator: " › ") ?? folder)
        path.isSelectable = true
        let tell = NSButton(title: "Tell My Browser", target: self, action: #selector(tellBrowser))
        tell.isEnabled = config != nil
        let remove = NSButton(title: "Uninstall…", target: self, action: #selector(uninstall))
        let gap = NSView()
        gap.setContentHuggingPriority(.init(1), for: .horizontal)
        let buttons = NSStackView(views: [remove, gap, tell])
        let stack = NSStackView(views: [label, path, buttons])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 4
        stack.setCustomSpacing(20, after: path)
        stack.edgeInsets = NSEdgeInsets(top: 20, left: 20, bottom: 20, right: 20)
        NSLayoutConstraint.activate([
            stack.widthAnchor.constraint(equalToConstant: 420),
            path.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -40),
            buttons.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -40),
        ])
        let window = NSWindow(
            contentRect: .zero, styleMask: [.titled, .closable], backing: .buffered, defer: false)
        window.title = "printshop Helper"
        window.contentView = stack
        window.setContentSize(stack.fittingSize)
        window.isRestorable = false
        window.isReleasedWhenClosed = false
        window.delegate = self
        window.center()
        self.window = window
        NSApp.setActivationPolicy(.regular)
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    @objc private func tellBrowser() {
        if let page = config?.page(helper: true) { NSWorkspace.shared.open(page) }
    }

    @objc private func uninstall() {
        let alert = NSAlert()
        alert.messageText = "Uninstall printshop Helper?"
        alert.informativeText = """
            Removed: this app, and what macOS remembers about it.
            Kept: your projects folder and everything in it.
            Other browsers and Macs: forget the helper in printshop’s Settings, or uninstall it there too.
            """
        alert.addButton(withTitle: "Uninstall")
        alert.addButton(withTitle: "Cancel")
        guard alert.runModal() == .alertFirstButtonReturn else { return }
        do {
            if let page = config?.page(helper: false) { NSWorkspace.shared.open(page) }
            try remove()
            NSApp.terminate(nil)
        } catch {
            say("It couldn’t be removed", "\(error.localizedDescription) Move printshop Helper to the Trash.")
        }
    }

    private func remove() throws {
        let app = Bundle.main.bundleURL
        let id = "local.printshop-helper"
        func run(_ tool: String, _ arguments: [String]) {
            let process = try? Process.run(URL(fileURLWithPath: tool), arguments: arguments)
            process?.waitUntilExit()
        }
        run("/usr/bin/tccutil", ["reset", "All", id])
        run(
            "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister",
            ["-u", app.path])
        try FileManager.default.removeItem(at: app)
        UserDefaults.standard.removePersistentDomain(forName: id)
    }
}

@main
struct Main {
    @MainActor
    static func main() {
        let helper = Helper()
        NSApplication.shared.delegate = helper
        NSApp.setActivationPolicy(.accessory)
        withExtendedLifetime(helper) { NSApp.run() }
    }
}
