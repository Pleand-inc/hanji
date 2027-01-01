import AppKit

let variant = ProcessInfo.processInfo.environment["VARIANT"] ?? "plain"
let file = ProcessInfo.processInfo.environment["LOG"] ?? "/tmp/view.log"
let has = { (word: String) in variant.contains(word) }

func write(_ line: String) {
  let data = Data("\(line)\n".utf8)
  if let handle = FileHandle(forWritingAtPath: file) {
    handle.seekToEndOfFile()
    handle.write(data)
    try? handle.close()
  } else {
    FileManager.default.createFile(atPath: file, contents: data)
  }
}

func shown(_ range: NSRange) -> String {
  range.location == NSNotFound ? "none" : "\(range.location)+\(range.length)"
}

final class Page: NSTextView {
  private var isVisited = false
  private var sent = 0

  override func keyDown(with event: NSEvent) {
    write("key \(event.characters ?? "-") before: '\(string)' marked \(shown(super.markedRange()))")
    isVisited = true
    super.keyDown(with: event)
    isVisited = false
    write("  after: '\(string)' marked \(shown(super.markedRange()))")
    if has("empties") {
      takeWhatWasTyped()
    }
  }

  private func takeWhatWasTyped() {
    let all = string as NSString
    let marked = super.markedRange()
    let isComposing = marked.location != NSNotFound && marked.length > 0
    let end = isComposing ? marked.location : all.length
    let confirmed = end > sent ? all.substring(with: NSRange(location: sent, length: end - sent)) : ""
    let composition = isComposing ? all.substring(with: marked) : ""
    write("  told: '\(confirmed)' composing '\(composition)'")
    if isComposing {
      sent = end
    } else {
      string = ""
      sent = 0
    }
  }

  override func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    write("  setMarkedText \(text) selected \(shown(selectedRange)) replaces \(shown(replacementRange))")
    super.setMarkedText(text, selectedRange: selectedRange, replacementRange: replacementRange)
  }

  override func insertText(_ text: Any, replacementRange: NSRange) {
    write("  insertText \(text) replaces \(shown(replacementRange))")
    super.insertText(text, replacementRange: replacementRange)
  }

  override func unmarkText() {
    write("  unmarkText")
    super.unmarkText()
  }

  override func selectedRange() -> NSRange {
    let range = has("no-selection") && isVisited && !super.hasMarkedText()
      ? NSRange(location: NSNotFound, length: 0) : super.selectedRange()
    if isVisited {
      write("  selectedRange -> \(shown(range))")
    }
    return range
  }

  override func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?)
    -> NSAttributedString?
  {
    let found = has("no-substring")
      ? nil : super.attributedSubstring(forProposedRange: range, actualRange: actualRange)
    write("  attributedSubstring \(shown(range)) -> \(found?.string ?? "nil")")
    return found
  }

  override func doCommand(by selector: Selector) {
    write("  doCommand \(selector)")
  }
}

final class OwnClient: NSView, @preconcurrency NSTextInputClient {
  private var marked = ""

  override var acceptsFirstResponder: Bool { true }

  override func keyDown(with event: NSEvent) {
    write("key \(event.characters ?? "-") marked '\(marked)'")
    interpretKeyEvents([event])
    write("  after: marked '\(marked)'")
  }

  override func doCommand(by selector: Selector) { write("  doCommand \(selector)") }

  func insertText(_ text: Any, replacementRange: NSRange) {
    marked = ""
    write("  insertText \(text) replaces \(shown(replacementRange))")
  }

  func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    marked = (text as? NSAttributedString)?.string ?? (text as? String) ?? ""
    write("  setMarkedText \(marked) selected \(shown(selectedRange)) replaces \(shown(replacementRange))")
  }

  func unmarkText() {
    marked = ""
    write("  unmarkText")
  }

  func selectedRange() -> NSRange { NSRange(location: NSNotFound, length: 0) }

  func markedRange() -> NSRange {
    marked.isEmpty
      ? NSRange(location: NSNotFound, length: 0) : NSRange(location: 0, length: marked.utf16.count)
  }

  func hasMarkedText() -> Bool { !marked.isEmpty }

  func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?)
    -> NSAttributedString?
  {
    write("  attributedSubstring \(shown(range)) -> nil")
    return nil
  }

  func validAttributesForMarkedText() -> [NSAttributedString.Key] { [] }

  func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
    window?.convertToScreen(NSRect(x: 20, y: 20, width: 10, height: 20)) ?? .zero
  }

  func characterIndex(for point: NSPoint) -> Int { 0 }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let window = NSWindow(
  contentRect: NSRect(x: 200, y: 200, width: 500, height: 300), styleMask: [.titled, .closable],
  backing: .buffered, defer: false)
window.title = variant
let view: NSView = has("own-client") ? OwnClient(frame: .zero) : Page(frame: .zero)
if let page = view as? Page {
  page.alphaValue = has("clear") ? 0 : 1
  page.isRichText = !has("simple")
}
view.frame = NSRect(x: 0, y: 0, width: 500, height: 300)
window.contentView?.addSubview(view)
window.makeKeyAndOrderFront(nil)
window.makeFirstResponder(view)
app.activate(ignoringOtherApps: true)
app.run()
