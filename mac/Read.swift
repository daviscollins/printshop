// printshop-read: the server's reader of orders on a Mac, in the place of Tesseract and pdftotext. It takes a picture or
// a PDF on its input and writes the text. It runs inside the server's fence and needs no network.
//   printshop-read rows | scattered | pdf
import Foundation
import PDFKit
import Vision

struct Word {
    let text: String
    let box: CGRect // from the bottom left
}

/// What's on one line, left to right, as one line.
func rows(_ words: [Word]) -> [String] {
    var lines: [[Word]] = []
    for word in words.sorted(by: { $0.box.midY > $1.box.midY }) {
        if let first = lines.last?.first, abs(first.box.midY - word.box.midY) < min(first.box.height, word.box.height) / 2 {
            lines[lines.count - 1].append(word)
        } else {
            lines.append([word])
        }
    }
    return lines.map { $0.sorted { $0.box.minX < $1.box.minX }.map(\.text).joined(separator: "  ") }
}

func picture(_ data: Data) throws -> [Word] {
    guard let source = CGImageSourceCreateWithData(data as CFData, nil),
        let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
    else { exit(1) }
    let ask = VNRecognizeTextRequest()
    ask.recognitionLevel = .accurate
    ask.usesLanguageCorrection = false // it would "correct" names and numbers
    do { try VNImageRequestHandler(cgImage: image).perform([ask]) } catch {
        ask.recognitionLevel = .fast // the accurate one doesn't run everywhere, such as in an Intel program on Apple's processor
        try VNImageRequestHandler(cgImage: image).perform([ask])
    }
    return (ask.results ?? []).compactMap { seen in
        seen.topCandidates(1).first.map { Word(text: $0.string, box: seen.boundingBox) }
    }
}

func pdf(_ data: Data) -> String {
    guard let document = PDFDocument(data: data) else { exit(1) }
    var lines: [String] = []
    for number in 0..<document.pageCount {
        guard let page = document.page(at: number),
            let all = page.selection(for: page.bounds(for: .mediaBox))
        else { continue }
        let words = all.selectionsByLine().compactMap { line in
            line.string.map { Word(text: $0, box: line.bounds(for: page)) }
        }
        lines += rows(words)
    }
    return lines.joined(separator: "\n")
}

@main
struct Read {
    static func main() throws {
        let data = FileHandle.standardInput.readDataToEndOfFile()
        switch CommandLine.arguments.dropFirst().first {
        case "rows": print(rows(try picture(data)).joined(separator: "\n"))
        case "scattered": print(try picture(data).map(\.text).joined(separator: "\n"))
        case "pdf": print(pdf(data))
        default: exit(2)
        }
    }
}
