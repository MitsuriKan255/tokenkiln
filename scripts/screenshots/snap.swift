// Renders a page offscreen in WebKit and saves it as PNG.
// usage: snap <http-url | html-file> <out.png> <width> <height> <scale>
import AppKit
import WebKit

let a = CommandLine.arguments
if a.count != 6 || Double(a[3]) == nil || Double(a[4]) == nil || Double(a[5]) == nil {
  FileHandle.standardError.write("usage: snap <http-url | html-file> <out.png> <width> <height> <scale>\n".data(using: .utf8)!)
  exit(2)
}
let w = Double(a[3])!, h = Double(a[4])!, scale = Double(a[5])!
let out = a[2]
let app = NSApplication.shared
let win = NSWindow(contentRect: NSRect(x: -8000, y: 0, width: w, height: h), styleMask: [.borderless], backing: .buffered, defer: false)
let view = WKWebView(frame: NSRect(x: 0, y: 0, width: w, height: h))

class Done: NSObject, WKNavigationDelegate {
  func webView(_ v: WKWebView, didFinish n: WKNavigation!) {
    DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) {
      let c = WKSnapshotConfiguration()
      c.rect = CGRect(x: 0, y: 0, width: w, height: h)
      c.snapshotWidth = NSNumber(value: w * scale)
      v.takeSnapshot(with: c) { img, err in
        guard let img = img, let t = img.tiffRepresentation, let r = NSBitmapImageRep(data: t),
              let p = r.representation(using: .png, properties: [:]) else {
          FileHandle.standardError.write("snapshot failed: \(String(describing: err))\n".data(using: .utf8)!); exit(1)
        }
        do { try p.write(to: URL(fileURLWithPath: out)) } catch { exit(1) }
        exit(0)
      }
    }
  }
  func webView(_ v: WKWebView, didFail n: WKNavigation!, withError e: Error) { FileHandle.standardError.write("\(e)\n".data(using: .utf8)!); exit(1) }
  func webView(_ v: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError e: Error) { FileHandle.standardError.write("\(e)\n".data(using: .utf8)!); exit(1) }
}
let done = Done()
view.navigationDelegate = done
win.contentView = view
if a[1].hasPrefix("http://") || a[1].hasPrefix("https://") {
  view.load(URLRequest(url: URL(string: a[1])!))
} else {
  let f = URL(fileURLWithPath: a[1])
  view.loadFileURL(f, allowingReadAccessTo: f.deletingLastPathComponent())
}
app.run()
