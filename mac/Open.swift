// Opening a project's own file in Bambu Studio, when a link on the page asks.
import AppKit

@MainActor
func say(_ title: String, _ text: String) {
    NSApp.activate(ignoringOtherApps: true)
    let alert = NSAlert()
    (alert.messageText, alert.informativeText) = (title, text)
    alert.runModal()
}

/// `folder` is the projects folder, as chosen on this Mac.
@MainActor
func openModel(_ link: URL, in folder: String) async {
    do {
        let model = try file(try asked(link), in: folder)
        guard try await fetch(model) else { return }
        // Asked again, now that the file is here
        let real = try file(try asked(link), in: folder)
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
@MainActor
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
