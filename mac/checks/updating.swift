// Tries the rules for updating. check.sh builds and runs it.
import Foundation

@main
struct Checks {
    static func main() {
        var failed = 0
        func expect(_ what: String, _ isSo: Bool) {
            if !isSo { failed += 1; print("✗ \(what)") }
        }
        for good in ["1.7.0", "0.0.1", "123456.0.10"] { expect("version \(good)", Version(good)?.description == good) }
        for bad in ["", "1.7", "1.7.0.1", "1..0", "v1.7.0", "1.7.0-test.1", "1.7.x", "1.7.1234567", "1.7.٣", " 1.7.0", "-1.0.0"] {
            expect("no version \(bad)", Version(bad) == nil)
        }
        expect("1.10.0 is after 1.9.9", Version("1.10.0")! > Version("1.9.9")!)
        func request(_ text: String) -> Bool { readRequest(Data(text.utf8)) != nil }
        expect("a request", request("3f9a01bc\n1.7.1\n"))
        for bad in ["", "3f9a01bc\n1.7.1", "3f9a01bc\n1.7.1\n\n", "3F9A01BC\n1.7.1\n", "3f9a01b\n1.7.1\n", "3f9a01bc\n../x\n",
            "3f9a01bc\r\n1.7.1\r\n", "3f9a01bc\n1.7.1\n" + String(repeating: "a", count: 100)]
        {
            expect("no request \(bad.debugDescription)", !request(bad))
        }
        let sum = String(repeating: "ab", count: 32)
        expect("a sum", readSum("\(sum)  printshop.dmg\n", for: "printshop.dmg") == sum)
        expect("another file's sum", readSum("\(sum)  other.dmg\n", for: "printshop.dmg") == nil)
        expect("half a sum", readSum("abab  printshop.dmg\n", for: "printshop.dmg") == nil)
        func why(_ from: String?, _ to: String, _ newest: String?) -> String? {
            refusal(from: from.flatMap(Version.init), to: Version(to)!, newest: newest.flatMap(Version.init))
        }
        expect("installs", why("1.7.0", "1.7.1", "1.7.1") == nil)
        expect("not a release", why(nil, "1.7.1", "1.7.1") == "not-a-release")
        expect("withdrawn", why("1.7.0", "1.7.1", "1.7.0") == "withdrawn" && why("1.7.0", "1.7.1", nil) == "withdrawn")
        expect("not the newest", why("1.7.0", "1.7.1", "1.8.0") == "not-newest")
        expect("not a successor", why("1.7.1", "1.7.1", "1.7.1") == "not-a-successor")
        expect("big", why("1.7.0", "2.0.0", "2.0.0") == "big")
        if failed > 0 { exit(1) }
        print("✓ what may be installed")
    }
}
