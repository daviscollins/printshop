// printshop for the Mac: sets printshop up on this Mac, or only opens project files for one that runs elsewhere, and
// takes all of it away again.
import AppKit
import ServiceManagement
import SwiftUI

@MainActor
final class App: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuItemValidation {
    private let model = Model()
    private var window: NSWindow?
    private var wasAsked = false
    private var watching: Timer?
    private var hasRestarted = false
    private var hasPickedUp = false
    private var misses = 0
    private let service = Login.service
    private let web = URLSession(configuration: .ephemeral) // keeps nothing on the disk

    // MARK: What was chosen

    private var defaults: UserDefaults { .standard }

    private func read() {
        if let told = NSDictionary(contentsOf: Install.settings) {
            model.role = .server
            model.folder = told["folder"] as? String
        } else if defaults.string(forKey: "role") == Role.files.rawValue {
            model.role = .files
            model.folder = defaults.string(forKey: "folder")
            model.address = defaults.string(forKey: "address") ?? model.address
        }
    }

    private func saveServer() throws {
        try FileManager.default.createDirectory(at: Install.folder, withIntermediateDirectories: true)
        try ((model.folder.map { ["folder": $0] } ?? [:]) as NSDictionary).write(to: Install.settings)
    }

    /// printshop's page, which keeps in the browser whether files can be opened from it.
    private func page(opening: Bool) -> URL? {
        let base = model.role == .server ? Install.address(port: model.port) : model.address
        return URL(string: "\(base)/#helper=\(opening ? "on" : "off")")
    }

    // MARK: Starting

    func application(_ application: NSApplication, open urls: [URL]) {
        wasAsked = true
        read()
        Task {
            if let link = urls.first {
                if let folder = model.folder {
                    await openModel(link, in: folder)
                } else {
                    say("\(Install.name) isn’t set up", "Open it and set it up first.")
                }
            }
            if window == nil { NSApp.terminate(nil) }
        }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        if wasAsked { return }
        let path = Bundle.main.bundlePath
        if path.hasPrefix("/Volumes/") || path.contains("/AppTranslocation/") {
            say("Move \(Install.name) first", "Drag it to your Applications folder and open it there.")
            return NSApp.terminate(nil)
        }
        read()
        switch model.role {
        case .server:
            model.screen = .running
            watch()
        case .files:
            lookForFolder()
            model.screen = .files
        case nil: model.screen = .first
        }
        show()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { window != nil }

    private func show() {
        if window == nil {
            let host = NSHostingController(rootView: Panel(model: model, actions: actions))
            host.sizingOptions = [.preferredContentSize]
            let made = NSWindow(contentViewController: host)
            made.styleMask = [.titled, .closable, .miniaturizable, .fullSizeContentView]
            made.title = Install.name
            made.titleVisibility = .hidden
            made.titlebarAppearsTransparent = true
            made.isMovableByWindowBackground = true
            made.isRestorable = false
            made.isReleasedWhenClosed = false
            made.delegate = self
            made.center()
            window = made
        }
        NSApp.mainMenu = menus()
        NSApp.setActivationPolicy(.regular)
        window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    private var actions: Actions {
        Actions(
            choose: { [unowned self] role in
                model.role = role
                let usual = Install.usualProjects
                model.folder = FileManager.default.fileExists(atPath: usual) ? usual : nil
                model.screen = .setup(role)
            },
            back: { [unowned self] in
                model.role = nil
                model.screen = .first
            },
            changeFolder: { [unowned self] in changeFolder() },
            changeAddress: { [unowned self] in changeAddress() },
            setUp: { [unowned self] in Task { await setUp() } },
            openBrowser: { [unowned self] in openBrowser() },
            copyAddress: { [unowned self] in
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString("http://" + model.homeName, forType: .string)
            },
            showFolder: { [unowned self] in showFolder() },
            how: { say("On the other Mac", "Download printshop there and choose Only open files.") },
            allow: { SMAppService.openSystemSettingsLoginItems() },
            askUninstall: { [unowned self] in askUninstall() },
            cancelUninstall: { [unowned self] in
                model.screen = switch model.role {
                case .server: .running
                case .files: .files
                case nil: .first
                }
            },
            uninstall: { [unowned self] in Task { await uninstall() } })
    }

    // MARK: Setting up

    private func changeFolder() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.prompt = "Choose"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        model.folder = url.path
        lookForFolder()
        switch model.screen { // before setting up, nothing is saved yet
        case .files: defaults.set(model.folder, forKey: "folder")
        case .running:
            do { try saveServer() } catch { return say("The folder wasn’t changed", error.localizedDescription) }
            model.state = .starting
            Task.detached { Login.restart() } // the fence is made for the folder when the server starts
        default: break
        }
    }

    private func lookForFolder() {
        model.folderIsThere = model.folder.map { FileManager.default.fileExists(atPath: $0) } ?? false
    }

    private func changeAddress() {
        let alert = NSAlert()
        alert.messageText = "Where is printshop?"
        let field = NSTextField(string: model.address)
        field.frame = NSRect(x: 0, y: 0, width: 260, height: 24)
        alert.accessoryView = field
        alert.addButton(withTitle: "OK")
        alert.addButton(withTitle: "Cancel")
        guard alert.runModal() == .alertFirstButtonReturn else { return }
        var text = field.stringValue.trimmingCharacters(in: .whitespaces)
        while text.hasSuffix("/") { text.removeLast() }
        if !text.contains("://") { text = "http://" + text }
        let plain = #"^https?://([A-Za-z0-9.-]+|\[[0-9A-Fa-f:]+\])(:[0-9]+)?$"#
        guard text.range(of: plain, options: .regularExpression) != nil else {
            return say("That isn’t an address", "Use the one printshop opens at, such as printshop.local.")
        }
        model.address = text
    }

    private func setUp() async {
        model.busy = true
        defer { model.busy = false }
        if model.role == .files {
            defaults.set(Role.files.rawValue, forKey: "role")
            defaults.set(model.folder, forKey: "folder")
            defaults.set(model.address, forKey: "address")
            model.screen = .files
            return openBrowser()
        }
        do {
            try saveServer()
            try service.register()
        } catch where service.status != .requiresApproval {
            try? FileManager.default.removeItem(at: Install.settings)
            return say("printshop couldn’t be started", error.localizedDescription)
        } catch {}
        model.screen = .running
        model.busy = false
        // If an earlier build was set up here, macOS only starts this one after it's turned off and on, which watching does
        hasRestarted = false
        watch()
        for _ in 0..<60 {
            if model.state == .running { return openBrowser() }
            try? await Task.sleep(for: .milliseconds(500))
        }
    }

    // MARK: Once it runs

    private func answers() async -> Bool {
        if let text = try? String(contentsOf: Install.chosenPort, encoding: .utf8), let port = Int(text) { model.port = port }
        guard let url = URL(string: "http://127.0.0.1:\(model.port)/api/ping") else { return false }
        var request = URLRequest(url: url)
        request.timeoutInterval = 2
        let response = try? await web.data(for: request).1
        return (response as? HTTPURLResponse)?.statusCode == 200
    }

    /// Looks now and then whether the server answers. macOS doesn't start it again after the app was replaced, until
    /// it's turned off and on, so that's done once.
    private func watch() {
        watching?.invalidate()
        misses = 0
        watching = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] _ in
            Task { @MainActor in await self?.look() }
        }
        watching?.fire()
    }

    private func look() async {
        lookForFolder()
        if model.busy { return }
        // The updater turns the server off and on by itself. One that was cut off is finished first
        if Updater.isUnfinished {
            model.state = .starting
            misses = 0
            if !hasPickedUp {
                hasPickedUp = true
                Updater.launch()
            }
            return
        }
        if service.status == .requiresApproval {
            model.state = .needsApproval
        } else if await answers() {
            (model.state, misses) = (.running, 0)
        } else {
            misses += 1
            if misses < 3 { return }
            if hasRestarted {
                model.state = .stopped
            } else {
                hasRestarted = true
                misses = 0
                model.state = .starting
                await Task.detached { Login.restart() }.value
            }
        }
    }

    private func openBrowser() {
        if let page = page(opening: true) { NSWorkspace.shared.open(page) }
    }

    private func showFolder() {
        if let folder = model.folder { NSWorkspace.shared.open(URL(fileURLWithPath: folder, isDirectory: true)) }
    }

    // MARK: Uninstalling

    private func askUninstall() {
        if Updater.isUnfinished { return say("An update is being installed", "Uninstall when it’s done.") }
        // Before anything is removed: half an uninstall would be worse than none
        let files = FileManager.default, app = Bundle.main.bundleURL
        guard files.isWritableFile(atPath: app.path), files.isWritableFile(atPath: app.deletingLastPathComponent().path) else {
            return say("Your account can’t remove \(Install.name)", "Uninstall it from an administrator’s account.")
        }
        model.deleteLibrary = false
        model.hasLibrary = !((try? files.contentsOfDirectory(atPath: Install.data.path)) ?? []).isEmpty
        model.screen = .uninstall
        show()
    }

    private func uninstall() async {
        model.busy = true
        watching?.invalidate()
        let files = FileManager.default
        let app = Bundle.main.bundleURL
        do {
            // The browser is told while the page can still be had from here
            if let page = page(opening: false) { NSWorkspace.shared.open(page) }
            if model.role == .server {
                try await Task.sleep(for: .seconds(3))
                if service.status != .notRegistered { try await service.unregister() }
            }
            func run(_ tool: String, _ arguments: [String]) {
                (try? Process.run(URL(fileURLWithPath: tool), arguments: arguments))?.waitUntilExit()
            }
            run("/usr/bin/tccutil", ["reset", "All", Install.identifier])
            run(Install.register, ["-u", app.path])
            // The library goes only if that was ticked, whatever this Mac is for now: it may be from an earlier time
            if model.deleteLibrary, files.fileExists(atPath: Install.data.path) { try files.removeItem(at: Install.data) }
            for made in [Install.settings, Install.chosenPort, Install.updates, Install.log, Install.olderLog, Install.temporary] {
                try? files.removeItem(at: made)
            }
            let kept = files.fileExists(atPath: Install.data.path)
            if !kept { rmdir(Install.folder.path) } // only if nothing else is in it
            try files.removeItem(at: app)
            let library = files.homeDirectoryForCurrentUser.appendingPathComponent("Library")
            for made in ["Caches/\(Install.identifier)", "HTTPStorages/\(Install.identifier)",
                "Saved Application State/\(Install.identifier).savedState"]
            {
                try? files.removeItem(at: library.appendingPathComponent(made))
            }
            if kept { say("\(Install.name) is uninstalled", "Your library is in Application Support › \(Install.name).") }
            // macOS writes the preferences again as an app ends, so they're removed by something that outlives it
            let after = "while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; defaults delete \"$2\"; rm -f \"$3\""
            let preferences = library.appendingPathComponent("Preferences/\(Install.identifier).plist").path
            _ = try? Process.run(
                URL(fileURLWithPath: "/bin/sh"),
                arguments: ["-c", after, "sh", "\(getpid())", Install.identifier, preferences])
            NSApp.terminate(nil)
        } catch {
            model.busy = false
            say("It couldn’t all be removed", "\(error.localizedDescription) Try again.")
        }
    }

    // MARK: The menu bar

    /// Only there with the window: while just opening a file, the app has no place in the menu bar or the Dock.
    private func menus() -> NSMenu {
        let name = Install.name
        func item(_ title: String, _ action: Selector, _ key: String = "", to target: AnyObject? = nil) -> NSMenuItem {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: key)
            item.target = target
            return item
        }
        let others = item("Hide Others", #selector(NSApplication.hideOtherApplications(_:)), "h")
        others.keyEquivalentModifierMask = [.command, .option]
        let menus: [(String, [NSMenuItem])] = [
            (name, [
                item("About \(name)", #selector(NSApplication.orderFrontStandardAboutPanel(_:))),
                .separator(),
                item("Uninstall \(name)…", #selector(menuUninstall), to: self),
                .separator(),
                item("Hide \(name)", #selector(NSApplication.hide(_:)), "h"),
                others,
                item("Show All", #selector(NSApplication.unhideAllApplications(_:))),
                .separator(),
                item("Quit \(name)", #selector(NSApplication.terminate(_:)), "q"),
            ]),
            ("File", [
                item("Open in Browser", #selector(menuBrowser), "b", to: self),
                item("Show Projects Folder", #selector(menuFolder), "o", to: self),
                item("Change Projects Folder…", #selector(menuChangeFolder), to: self),
                .separator(),
                item("Close Window", #selector(NSWindow.performClose(_:)), "w"),
            ]),
            ("Edit", [
                item("Cut", #selector(NSText.cut(_:)), "x"), item("Copy", #selector(NSText.copy(_:)), "c"),
                item("Paste", #selector(NSText.paste(_:)), "v"), item("Select All", #selector(NSText.selectAll(_:)), "a"),
            ]),
            ("Window", [
                item("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m"),
                item("Bring All to Front", #selector(NSApplication.arrangeInFront(_:))),
            ]),
        ]
        let bar = NSMenu()
        for (title, items) in menus {
            let menu = NSMenu(title: title)
            items.forEach(menu.addItem)
            bar.addItem(withTitle: title, action: nil, keyEquivalent: "").submenu = menu
            if title == "Window" { NSApp.windowsMenu = menu }
        }
        return bar
    }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        switch item.action {
        case #selector(menuBrowser): model.role != nil && (model.role == .files || model.state == .running)
        case #selector(menuFolder): model.folder != nil && model.folderIsThere
        case #selector(menuChangeFolder): [.running, .files].contains(model.screen) && !Updater.isUnfinished
        case #selector(menuUninstall): !model.busy
        default: true
        }
    }

    @objc private func menuBrowser() { openBrowser() }
    @objc private func menuFolder() { showFolder() }
    @objc private func menuChangeFolder() { changeFolder() }
    @objc private func menuUninstall() { askUninstall() }
}

@main
struct Main {
    @MainActor
    static func main() {
        switch CommandLine.arguments.dropFirst().first {
        case "--update": return Updater().run()
        case "--renew": exit(Login.renew() ? 0 : 1)
        default: break
        }
        let app = App()
        NSApplication.shared.delegate = app
        NSApp.setActivationPolicy(.accessory)
        withExtendedLifetime(app) { NSApp.run() }
    }
}
