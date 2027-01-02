// The one window, shown when the helper is opened by itself. The newest look where macOS has it.
import SwiftUI

struct HelperView: View {
    /// The projects folder as Finder names it, or nil before the installer has said.
    let folder: String?
    let tell: () -> Void
    let show: () -> Void
    let uninstall: () -> Void

    var body: some View {
        VStack(spacing: 20) {
            VStack(spacing: 8) {
                Image(nsImage: NSApp.applicationIconImage)
                    .resizable()
                    .frame(width: 96, height: 96)
                Text("printshop Helper").font(.title2.bold())
                Text("Opens project files in Bambu Studio").foregroundStyle(.secondary)
            }
            HStack(spacing: 12) {
                Image(systemName: "folder.fill").font(.title2).foregroundStyle(.tint)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Projects folder").font(.caption).foregroundStyle(.secondary)
                    Text(folder ?? "Not set up").fixedSize(horizontal: false, vertical: true)
                }
                Spacer(minLength: 0)
                Button("Show", action: show).disabled(folder == nil)
            }
            .padding(14)
            .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
            VStack(spacing: 10) {
                Button(action: tell) { Text("Tell My Browser").frame(maxWidth: .infinity) }
                    .modifier(Prominent())
                    .controlSize(.large)
                    .keyboardShortcut(.defaultAction)
                    .disabled(folder == nil)
                Button("Uninstall…", action: uninstall)
                    .buttonStyle(.plain)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(.horizontal, 24)
        .padding(.bottom, 20)
        .frame(width: 340)
    }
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
