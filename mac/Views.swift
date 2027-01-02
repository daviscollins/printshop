// The one window's faces, in the helper's style: first launch, before setting up, once it runs, and uninstall.
import SwiftUI

enum Role: String { case server, files }

enum Screen: Equatable { case first, setup(Role), running, files, uninstall }

enum State_ { case starting, running, stopped, needsApproval }

@MainActor
final class Model: ObservableObject {
    @Published var screen = Screen.first
    @Published var role: Role?
    @Published var folder: String?
    @Published var address = "http://printshop.local"
    @Published var state = State_.starting
    @Published var port = Install.port
    @Published var deleteLibrary = false
    @Published var busy = false
    /// Whether there's a library on this Mac, also one that was kept from before. Only the owner's tick deletes it.
    @Published var hasLibrary = false
    @Published var folderIsThere = true

    /// The folder as Finder names it: "iCloud Drive › 3D Prints".
    var folderName: String? {
        folder.map { FileManager.default.componentsToDisplay(forPath: $0)?.suffix(2).joined(separator: " › ") ?? $0 }
    }
    var homeName: String { Install.host + ".local" + (port == 80 ? "" : ":\(port)") }
}

struct Actions {
    var choose: (Role) -> Void = { _ in }
    var back: () -> Void = {}
    var changeFolder: () -> Void = {}
    var changeAddress: () -> Void = {}
    var setUp: () -> Void = {}
    var openBrowser: () -> Void = {}
    var copyAddress: () -> Void = {}
    var showFolder: () -> Void = {}
    var how: () -> Void = {}
    var allow: () -> Void = {}
    var askUninstall: () -> Void = {}
    var cancelUninstall: () -> Void = {}
    var uninstall: () -> Void = {}
}

private struct Head: View {
    let line: String
    var body: some View {
        VStack(spacing: 8) {
            Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 96, height: 96)
            Text(Install.name).font(.title2.bold())
            Text(line).foregroundStyle(.secondary)
        }
    }
}

private struct Card<Content: View>: View {
    @ViewBuilder let content: Content
    var body: some View {
        HStack(spacing: 12) { content }
            .padding(14)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
    }
}

private struct Symbol: View {
    let name: String
    var body: some View { Image(systemName: name).font(.title2).foregroundStyle(.tint).frame(width: 30) }
}

private struct Row: View {
    let symbol: String, small: String, big: String
    var body: some View {
        Symbol(name: symbol)
        VStack(alignment: .leading, spacing: 2) {
            Text(small).font(.caption).foregroundStyle(.secondary)
            Text(big).fixedSize(horizontal: false, vertical: true)
        }
        Spacer(minLength: 0)
    }
}

/// The buttons in cards are one width, so that their edges line up.
private struct Small: View {
    let title: String
    let action: () -> Void
    var body: some View { Button(action: action) { Text(title).frame(width: 48) } }
}

/// Liquid Glass on macOS 26 and later.
private struct Prominent: ViewModifier {
    func body(content: Content) -> some View {
        if #available(macOS 26.0, *) {
            content.buttonStyle(.glassProminent)
        } else {
            content.buttonStyle(.borderedProminent)
        }
    }
}

private struct Primary: View {
    let title: String
    let action: () -> Void
    var body: some View {
        Button(action: action) { Text(title).frame(maxWidth: .infinity) }
            .modifier(Prominent()).controlSize(.large).keyboardShortcut(.defaultAction)
    }
}

private struct Quiet: View {
    let title: String
    let action: () -> Void
    var body: some View { Button(title, action: action).buttonStyle(.plain).foregroundStyle(.secondary) }
}

private struct Choice: View {
    let symbol: String, title: String, line: String
    let action: () -> Void
    var body: some View {
        Button(action: action) {
            Card {
                Symbol(name: symbol)
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).fontWeight(.semibold)
                    Text(line).font(.caption).foregroundStyle(.secondary)
                }
                Spacer(minLength: 0)
                Image(systemName: "chevron.right").foregroundStyle(.tertiary)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}

/// What's behind the window shows through it.
private struct Glass: NSViewRepresentable {
    func makeNSView(context: Context) -> NSVisualEffectView {
        let view = NSVisualEffectView()
        view.material = .underWindowBackground
        return view
    }
    func updateNSView(_ view: NSVisualEffectView, context: Context) {}
}

struct Panel: View {
    @ObservedObject var model: Model
    let actions: Actions

    var body: some View {
        VStack(spacing: 20) {
            switch model.screen {
            case .first: first
            case .setup(let role): setup(role)
            case .running: running
            case .files: files
            case .uninstall: uninstall
            }
        }
        .padding(.horizontal, 24)
        .padding(.bottom, 20)
        .frame(width: 380)
        .background(Glass().ignoresSafeArea())
    }

    @ViewBuilder private var first: some View {
        Head(line: "What is this Mac for?")
        VStack(spacing: 10) {
            Choice(symbol: "macmini.fill", title: "Run printshop here", line: "For a Mac that stays on") {
                actions.choose(.server)
            }
            Choice(symbol: "laptopcomputer", title: "Only open files", line: "printshop runs on another Mac") {
                actions.choose(.files)
            }
        }
    }

    private var folderCard: some View {
        Card {
            Row(symbol: "folder.fill", small: "Projects folder", big: model.folderName ?? "Not chosen")
            Small(title: "Change", action: actions.changeFolder)
        }
    }

    /// A folder that was moved or never chosen can be put right here. Any other is changed from the menu.
    @ViewBuilder private var folderButton: some View {
        if model.folder != nil && model.folderIsThere {
            Small(title: "Show", action: actions.showFolder)
        } else {
            Small(title: "Change", action: actions.changeFolder)
        }
    }

    @ViewBuilder private func setup(_ role: Role) -> some View {
        Head(line: "Ready to set up")
        VStack(spacing: 10) {
            folderCard
            if role == .server {
                Card { Row(symbol: "power", small: "Starts by itself", big: "When you log in") }
                Card {
                    Row(symbol: "books.vertical.fill", small: "Your library is kept in",
                        big: "Application Support › \(Install.name)")
                }
            } else {
                Card {
                    Row(symbol: "network", small: "printshop is at",
                        big: model.address.replacingOccurrences(of: "http://", with: ""))
                    Small(title: "Change", action: actions.changeAddress)
                }
            }
        }
        VStack(spacing: 10) {
            Primary(title: model.busy ? "Setting Up…" : "Set Up", action: actions.setUp)
                .disabled((role == .files && model.folder == nil) || model.busy)
            Quiet(title: "Back", action: actions.back).disabled(model.busy)
        }
    }

    @ViewBuilder private var running: some View {
        switch model.state {
        case .starting: Head(line: "Starting…")
        case .running: Head(line: "Running")
        case .stopped: Head(line: "Not running")
        case .needsApproval: Head(line: "Waiting for your OK")
        }
        VStack(spacing: 10) {
            Card {
                Row(symbol: "network", small: "At home, open", big: model.homeName)
                Small(title: "Copy", action: actions.copyAddress)
            }
            Card {
                Row(symbol: "folder.fill", small: "Projects folder", big: model.folderName ?? "Not chosen")
                folderButton
            }
            Card {
                Row(symbol: "laptopcomputer", small: "Another Mac", big: "Open files there too")
                Small(title: "How?", action: actions.how)
            }
        }
        VStack(spacing: 10) {
            if model.state == .needsApproval {
                Primary(title: "Allow in System Settings", action: actions.allow)
            } else {
                Primary(title: "Open in Browser", action: actions.openBrowser).disabled(model.state != .running)
            }
            Quiet(title: "Uninstall…", action: actions.askUninstall)
        }
    }

    @ViewBuilder private var files: some View {
        Head(line: "Opens project files in Bambu Studio")
        Card {
            Row(symbol: "folder.fill", small: "Projects folder", big: model.folderName ?? "Not chosen")
            folderButton
        }
        VStack(spacing: 10) {
            Primary(title: "Tell My Browser", action: actions.openBrowser)
            Quiet(title: "Uninstall…", action: actions.askUninstall)
        }
    }

    @ViewBuilder private var uninstall: some View {
        Head(line: "Uninstall from this Mac?")
        Card {
            VStack(alignment: .leading, spacing: 10) {
                Text("Your project files stay.")
                // Only where there is a library
                if model.hasLibrary {
                    Toggle("Also delete the library", isOn: $model.deleteLibrary)
                    Text("Spools, prints, printers and sign-ins")
                        .font(.caption).foregroundStyle(.secondary).padding(.top, -6).padding(.leading, 20)
                }
            }
            Spacer(minLength: 0)
        }
        HStack(spacing: 10) {
            Button(action: actions.cancelUninstall) { Text("Cancel").frame(maxWidth: .infinity) }
                .controlSize(.large).keyboardShortcut(.cancelAction)
            Button(action: actions.uninstall) { Text("Uninstall").frame(maxWidth: .infinity) }
                .modifier(Prominent()).tint(.red).controlSize(.large)
        }
        .disabled(model.busy)
    }
}
