import AppKit

let variant = ProcessInfo.processInfo.environment["VARIANT"] ?? "none"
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

let none = NSRange(location: NSNotFound, length: 0)

func words(_ text: Any) -> String { (text as? NSAttributedString)?.string ?? (text as? String) ?? "" }

final class Held: NSView, @preconcurrency NSTextInputClient {
  private var confirmed = ""
  private var marked = ""
  private var chosen = NSRange(location: 0, length: 0)
  private var sent = ""

  private var told: String { has("confirmed") ? confirmed : "" }
  private var before: Int { told.utf16.count }
  private var all: NSString { (told + marked) as NSString }

  override var acceptsFirstResponder: Bool { true }

  override func keyDown(with event: NSEvent) {
    write("key \(event.characters ?? "-") marked '\(marked)'")
    visit(event)
    if confirmed == event.characters, marked.isEmpty, confirmed.unicodeScalars.count == 1,
      confirmed.unicodeScalars.allSatisfy({ ("\u{3131}"..."\u{318E}").contains($0) })
    {
      write("  again")
      confirmed = ""
      visit(event)
    }
    sent += confirmed
    confirmed = ""
    write("  after: sent '\(sent)' marked '\(marked)'")
  }

  private func visit(_ event: NSEvent) { interpretKeyEvents([event]) }

  override func doCommand(by selector: Selector) { write("  doCommand \(selector)") }

  private func keep(_ range: NSRange) -> String {
    range.location == NSNotFound ? confirmed : all.substring(to: min(range.location, all.length))
  }

  func insertText(_ text: Any, replacementRange: NSRange) {
    write("  insertText \(words(text)) replaces \(shown(replacementRange))")
    confirmed = keep(replacementRange) + words(text)
    marked = ""
    chosen = NSRange(location: 0, length: 0)
  }

  func setMarkedText(_ text: Any, selectedRange: NSRange, replacementRange: NSRange) {
    write("  setMarkedText \(words(text)) selected \(shown(selectedRange)) replaces \(shown(replacementRange))")
    confirmed = keep(replacementRange)
    marked = words(text)
    chosen = selectedRange
  }

  func unmarkText() {
    write("  unmarkText")
    confirmed += marked
    marked = ""
    chosen = NSRange(location: 0, length: 0)
  }

  func selectedRange() -> NSRange {
    let range =
      has("nowhere") && marked.isEmpty && told.isEmpty
      ? none : NSRange(location: before + (marked.isEmpty ? 0 : chosen.location), length: chosen.length)
    write("  selectedRange -> \(shown(range))")
    return range
  }

  func markedRange() -> NSRange {
    let range = marked.isEmpty ? none : NSRange(location: before, length: marked.utf16.count)
    write("  markedRange -> \(shown(range))")
    return range
  }

  func hasMarkedText() -> Bool { !marked.isEmpty }

  func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?)
    -> NSAttributedString?
  {
    let end = min(range.location + range.length, all.length)
    let found =
      has("substring") && range.location != NSNotFound && range.location < end
      ? NSRange(location: range.location, length: end - range.location) : nil
    write("  attributedSubstring \(shown(range)) -> \(found.map { all.substring(with: $0) } ?? "nil")")
    guard let found else {
      return nil
    }
    actualRange?.pointee = found
    return NSAttributedString(string: all.substring(with: found))
  }

  func validAttributesForMarkedText() -> [NSAttributedString.Key] { [] }

  func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
    write("  firstRect \(shown(range))")
    return window?.convertToScreen(NSRect(x: 20, y: 220, width: 10, height: 20)) ?? .zero
  }

  func characterIndex(for point: NSPoint) -> Int { NSNotFound }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let window = NSWindow(
  contentRect: NSRect(x: 200, y: 200, width: 500, height: 300), styleMask: [.titled, .closable],
  backing: .buffered, defer: false)
window.title = variant
let view = Held(frame: NSRect(x: 0, y: 0, width: 500, height: 300))
window.contentView?.addSubview(view)
window.makeKeyAndOrderFront(nil)
window.makeFirstResponder(view)
app.activate(ignoringOtherApps: true)
app.run()
