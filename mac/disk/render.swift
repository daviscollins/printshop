// Draws background.svg as the picture Finder shows, sharp on both kinds of screen: swift render.swift <svg> <folder>
import AppKit

let arguments = CommandLine.arguments
guard arguments.count == 3, let drawing = NSImage(contentsOfFile: arguments[1]) else { exit(2) }
for scale in [1, 2] {
    let (width, height) = (Int(drawing.size.width) * scale, Int(drawing.size.height) * scale)
    let picture = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    picture.size = drawing.size // so that the larger one counts as the same picture
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: picture)
    drawing.draw(in: NSRect(origin: .zero, size: drawing.size))
    try! picture.representation(using: .png, properties: [:])!
        .write(to: URL(fileURLWithPath: "\(arguments[2])/background\(scale == 1 ? "" : "@2x").png"))
}
