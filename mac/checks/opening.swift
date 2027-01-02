// Tries the rules for opening files on a made-up folder. check.sh builds and runs it.
import Foundation

@main
struct Checks {
    static func main() throws {
        let files = FileManager.default
        let top = files.temporaryDirectory.appendingPathComponent("helper-checks-\(UUID().uuidString)")
        defer { try? files.removeItem(at: top) }
        let root = top.appendingPathComponent("3D Prints")
        let project = root.appendingPathComponent("Toys/Frog 🐸")
        try files.createDirectory(at: project, withIntermediateDirectories: true)
        try files.createDirectory(at: top.appendingPathComponent("3D Prints 2"), withIntermediateDirectories: true)
        for name in ["frog v2.3mf", "notes.txt", "Café.3MF"] {
            try Data().write(to: project.appendingPathComponent(name))
        }
        try Data().write(to: top.appendingPathComponent("3D Prints 2/other.3mf"))
        try files.createDirectory(at: project.appendingPathComponent("folder.3mf"), withIntermediateDirectories: true)
        try Data().write(to: project.appendingPathComponent(".away.3mf.icloud"))
        func link(_ name: String, to target: String) throws {
            try files.createSymbolicLink(atPath: project.appendingPathComponent(name).path, withDestinationPath: target)
        }
        try link("out.3mf", to: top.appendingPathComponent("3D Prints 2/other.3mf").path)
        try link("text.3mf", to: "notes.txt")
        try link("same.3mf", to: "frog v2.3mf")
        try link("away", to: top.appendingPathComponent("3D Prints 2").path)

        var failed = 0
        func expect(_ path: String, _ refusal: Refusal?) {
            var got: Refusal?
            do { _ = try file(path, in: root.path) } catch { got = error as? Refusal }
            if got != refusal {
                failed += 1
                print("✗ \(path): expected \(refusal?.message ?? "to open"), got \(got?.message ?? "to open")")
            }
        }
        for good in ["frog v2.3mf", "Café.3MF", "same.3mf", "away.3mf"] { expect("Toys/Frog 🐸/\(good)", nil) }
        expect("Toys/Frog 🐸/notes.txt", .model)
        expect("Toys/Frog 🐸/text.3mf", .model)
        expect("Toys/Frog 🐸/folder.3mf", .model)
        expect("Toys/Frog 🐸/out.3mf", .outside)
        expect("Toys/Frog 🐸/away/other.3mf", .outside)
        expect("../3D Prints 2/other.3mf", .outside)
        expect("Toys/../../3D Prints 2/other.3mf", .outside)
        expect(top.appendingPathComponent("3D Prints 2/other.3mf").path, .outside)
        expect("", .outside)
        expect("Toys//Frog 🐸/frog v2.3mf", .outside)
        expect("Toys/Frog 🐸/gone.3mf", .missing)

        let good = URL(string: "printshop-helper://open?path=Toys%2FFrog%2520%26%23.3mf")!
        if (try? asked(good)) != "Toys/Frog%20&#.3mf" { failed += 1; print("✗ a link's path isn't read as written") }
        for bad in ["printshop-helper://run?path=a.3mf", "printshop-helper://open", "bambustudioopen://open?path=a.3mf"] {
            if (try? asked(URL(string: bad)!)) != nil { failed += 1; print("✗ \(bad) was taken") }
        }
        if failed > 0 { exit(1) }
        print("✓ what may be opened")
    }
}
