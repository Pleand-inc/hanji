import AppKit

enum TestFailure: Error {
  case differs(String)
  case missing(String)
  case notRead(Malformed)
  case notDrawn(DrawFailure)
  case notStarted(any Error)
  case notWritten(any Error)
  case noTraces(any Error)
}

struct Test {
  let scenario: String
  let run: @MainActor () throws(TestFailure) -> Void

  init(_ scenario: String, _ run: @escaping @MainActor () throws(TestFailure) -> Void) {
    self.scenario = scenario
    self.run = run
  }
}

func expect(_ holds: Bool, _ what: String) throws(TestFailure) {
  guard holds else {
    throw .differs(what)
  }
}

func expect<Value: Equatable>(_ got: Value, is wanted: Value) throws(TestFailure) {
  guard got == wanted else {
    throw .differs("got \(got), wanted \(wanted)")
  }
}

func present<Value>(_ value: Value?, _ what: String) throws(TestFailure) -> Value {
  guard let value else {
    throw .missing(what)
  }
  return value
}

func order(_ kind: UInt8, _ write: (inout Writer) -> Void) throws(TestFailure) -> FromApp {
  do throws(Malformed) {
    return try FromApp(message(kind, write))
  } catch {
    throw .notRead(error)
  }
}

func message(_ kind: UInt8, _ write: (inout Writer) -> Void) -> Message {
  var writer = Writer()
  write(&writer)
  return Message(kind: kind, body: writer.bytes)
}

private let mark = ToApp.chosen(.max)

@MainActor
struct OtherSide {
  let desk: Desk
  let clipboard: NSPasteboard
  private let talk: Talk
  private let toWindow = Pipe()
  private let fromWindow = Pipe()

  init(notifier: MadeUpNotifier? = MadeUpNotifier()) throws(TestFailure) {
    let clipboard = NSPasteboard.withUniqueName()
    let desk = Desk(
      app: AppProgram(program: URL(filePath: "/nowhere/hanji-app")), arguments: [],
      clipboard: Clipboard(board: clipboard))
    if let notifier {
      desk.notify(through: notifier)
    }
    try self.init(of: desk, clipboard)
  }

  init(of desk: Desk, _ clipboard: NSPasteboard) throws(TestFailure) {
    self.desk = desk
    self.clipboard = clipboard
    talk = Talk(
      reading: toWindow.fileHandleForReading, writing: fromWindow.fileHandleForWriting)
    desk.begin(with: talk)
    try expect(told().isEmpty == false, "the window tells its state at the start")
  }

  func told() -> Data {
    talk.tell(mark)
    let end = mark.message.bytes
    var bytes = Data()
    while bytes.suffix(end.count) != end {
      bytes += fromWindow.fileHandleForReading.availableData
    }
    return Data(bytes.dropLast(end.count))
  }

  func expectTold(_ wanted: [ToApp]) throws(TestFailure) {
    let got = Array(told())
    let bytes = wanted.reduce(into: Data()) { $0 += $1.message.bytes }
    guard got == Array(bytes) else {
      throw .differs("got the bytes \(got), wanted \(wanted)")
    }
  }

  func compose(_ text: String) {
    desk.input.setMarkedText(
      text, selectedRange: NSRange(location: text.utf16.count, length: 0),
      replacementRange: NSRange(location: NSNotFound, length: 0))
    noticeTheChange()
  }

  func insert(_ text: String) {
    desk.input.insertText(text, replacementRange: NSRange(location: NSNotFound, length: 0))
    noticeTheChange()
  }

  private func noticeTheChange() {
    desk.input.textDidChange(
      Notification(name: NSText.didChangeNotification, object: desk.input))
  }
}

struct KeyToPress {
  let code: UInt16
  let letters: String
  let flags: NSEvent.ModifierFlags

  func event(
    as type: NSEvent.EventType = .keyDown, isARepeat: Bool = false
  ) throws(TestFailure) -> NSEvent {
    try present(
      NSEvent.keyEvent(
        with: type, location: .zero, modifierFlags: flags, timestamp: 1, windowNumber: 0,
        context: nil, characters: letters, charactersIgnoringModifiers: letters,
        isARepeat: isARepeat, keyCode: code),
      "an event of a key")
  }
}
