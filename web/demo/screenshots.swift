// Takes the README's four main screenshots from the demo, off screen, with the engine Safari uses. Run it with
// `npm run screenshots` in web/, on a Mac with Xcode or its command line tools. The iPhone Duo ones are taken by hand.
//   swift screenshots.swift <address of the demo> <folder to write to>
import AppKit
import WebKit

struct Shot {
  let name: String, path: String
  /// Run in the page once it has loaded, to put what matters in view.
  let arrange: String
}

let toTabs = "scrollTo(0, document.querySelector('[role=tablist]').getBoundingClientRect().top + scrollY - 16)"
let shots = [
  Shot(name: "filament", path: "/", arrange: "scrollTo(0, 0)"),
  Shot(name: "equipment", path: "/equipment", arrange: toTabs),
  Shot(name: "projects", path: "/projects", arrange: toTabs),
  Shot(name: "project", path: "/projects/Games/dice-tower", arrange: "0"),
]

/// WebKit leaves WebGPU out of its snapshots. So this keeps a copy of every frame that's drawn with it, and
/// `showCopies` puts the copies in place of the originals right before the picture is taken.
let keepCopies = """
  const copies = new Map(), drawn = new Set();
  let last = 0;
  const { getCurrentTexture } = GPUCanvasContext.prototype;
  GPUCanvasContext.prototype.getCurrentTexture = function () {
    drawn.add(this.canvas);
    return getCurrentTexture.call(this);
  };
  const { submit } = GPUQueue.prototype;
  GPUQueue.prototype.submit = function (work) {
    submit.call(this, work);
    if (drawn.size) last = performance.now();
    for (const canvas of drawn) {
      const copy = copies.get(canvas) ?? document.createElement("canvas");
      copies.set(canvas, copy);
      [copy.width, copy.height] = [canvas.width, canvas.height];
      copy.getContext("2d").drawImage(canvas, 0, 0);
    }
    drawn.clear();
  };
  window.showCopies = () => {
    for (const [canvas, copy] of copies) {
      if (!canvas.isConnected) continue;
      copy.className = canvas.className;
      copy.style.cssText = canvas.style.cssText;
      canvas.replaceWith(copy);
    }
  };
  // Every model in sight has been drawn, and has stopped getting sharper
  window.settled = () => {
    const views = [...document.querySelectorAll(".live3 canvas, .live3b canvas, #dlg canvas[role=img]")];
    const inSight = views.filter(canvas => {
      const { top, bottom, width } = canvas.getBoundingClientRect();
      const behindDialog = !canvas.closest("#dlg") && document.querySelector("#dlg:modal");
      return width && bottom > 0 && top < innerHeight && !behindDialog;
    });
    return inSight.every(canvas => copies.has(canvas)) && performance.now() - last > 1000;
  };
  """
struct Failure: LocalizedError { let errorDescription: String? }

let size = NSSize(width: 1280, height: 960)
let pixels = (width: 1920, height: 1440)

@MainActor
final class Camera: NSObject, WKNavigationDelegate {
  let view: WKWebView
  let window: NSWindow
  private var loaded: CheckedContinuation<Void, Error>?

  override init() {
    let settings = WKWebViewConfiguration()
    settings.websiteDataStore = .nonPersistent()
    settings.userContentController.addUserScript(
      WKUserScript(source: keepCopies, injectionTime: .atDocumentStart, forMainFrameOnly: true))
    view = WKWebView(frame: NSRect(origin: .zero, size: size), configuration: settings)
    // It has to be in a window to be drawn, but nobody needs to see it
    window = NSWindow(contentRect: NSRect(x: -20000, y: -20000, width: size.width, height: size.height),
                      styleMask: .borderless, backing: .buffered, defer: false)
    super.init()
    view.navigationDelegate = self
    // Nothing on a page moves while its window can't be seen, so don't let WebKit check
    let check = Selector(("_setWindowOcclusionDetectionEnabled:"))
    if view.responds(to: check) {
      typealias Setter = @convention(c) (AnyObject, Selector, Bool) -> Void
      unsafeBitCast(view.method(for: check), to: Setter.self)(view, check, false)
    }
    window.contentView = view
    window.orderBack(nil)
  }

  func webView(_: WKWebView, didFinish _: WKNavigation!) { loaded?.resume(); loaded = nil }
  func webView(_: WKWebView, didFail _: WKNavigation!, withError error: Error) { loaded?.resume(throwing: error); loaded = nil }
  func webView(_: WKWebView, didFailProvisionalNavigation _: WKNavigation!, withError error: Error) {
    loaded?.resume(throwing: error); loaded = nil
  }

  func run(_ script: String) async throws -> Any? {
    try await view.callAsyncJavaScript(script, arguments: [:], in: nil, contentWorld: .page)
  }

  func take(_ shot: Shot, from address: String, to folder: URL) async throws {
    try await withCheckedThrowingContinuation { (done: CheckedContinuation<Void, Error>) in
      loaded = done
      view.load(URLRequest(url: URL(string: address + shot.path)!))
    }
    try await Task.sleep(for: .seconds(2))
    _ = try await run("""
      const welcome = [...document.querySelectorAll("#dlg button")].find(b => b.textContent.trim() === "Look around");
      welcome?.click();
      await new Promise(r => setTimeout(r, 800));
      \(shot.arrange);
      document.activeElement?.blur();
      """)
    try await Task.sleep(for: .seconds(4)) // the name writes itself
    let settled = try await run("""
      for (let i = 0; i < 60 && !settled(); i++) await new Promise(r => setTimeout(r, 500));
      const done = settled();
      showCopies();
      await new Promise(r => setTimeout(r, 200));
      return done;
      """) as? Bool
    guard settled == true else { throw Failure(errorDescription: "\(shot.name): its 3D models weren't drawn") }
    let settings = WKSnapshotConfiguration()
    settings.snapshotWidth = NSNumber(value: pixels.width / Int(window.backingScaleFactor))
    let image = try await view.takeSnapshot(configuration: settings)
    let file = folder.appending(path: "\(shot.name).jpg")
    try jpeg(image).write(to: file)
    print("\(shot.name).jpg")
  }

  /// At the size and in the colors browsers expect, whatever display this Mac has.
  func jpeg(_ image: NSImage) throws -> Data {
    let context = CGContext(data: nil, width: pixels.width, height: pixels.height, bitsPerComponent: 8, bytesPerRow: 0,
                            space: CGColorSpace(name: CGColorSpace.sRGB)!,
                            bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
    context.interpolationQuality = .high
    let whole = CGRect(x: 0, y: 0, width: pixels.width, height: pixels.height)
    context.draw(image.cgImage(forProposedRect: nil, context: nil, hints: nil)!, in: whole)
    return NSBitmapImageRep(cgImage: context.makeImage()!).representation(using: .jpeg, properties: [.compressionFactor: 0.82])!
  }
}

guard CommandLine.arguments.count == 3 else {
  print("Use: swift screenshots.swift <address of the demo> <folder>")
  exit(1)
}
let app = NSApplication.shared
app.setActivationPolicy(.accessory) // no Dock icon, and it doesn't come to the front
Task { @MainActor in
  do {
    let camera = Camera()
    for shot in shots {
      try await camera.take(shot, from: CommandLine.arguments[1], to: URL(filePath: CommandLine.arguments[2]))
    }
    exit(0)
  } catch {
    print("Couldn't take them: \(error.localizedDescription)")
    exit(1)
  }
}
app.run()
