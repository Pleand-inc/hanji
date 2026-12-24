import AppKit

@MainActor
struct Clipboard {
  let board: NSPasteboard

  func holds(atMost longest: Int) -> ClipboardHolds {
    let files = board.readObjects(
      forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true])
    if let files = files as? [URL], !files.isEmpty {
      let paths = files.map { $0.path(percentEncoded: false) }
      let length = paths.reduce(0) { $0 + $1.utf8.count }
      return length > longest ? .more : .files(paths)
    }
    guard let text = board.string(forType: .string) else {
      return .neither
    }
    return text.utf8.count > longest ? .more : .text(text)
  }

  func write(_ text: String) -> Bool {
    board.clearContents()
    return board.setString(text, forType: .string)
  }
}
