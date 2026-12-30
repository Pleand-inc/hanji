import AppKit

final class ApplicationOfHanji: NSApplication {
  var quickTerminal: QuickTerminal?

  override func sendEvent(_ event: NSEvent) {
    if quickTerminal?.takes(event) != true {
      super.sendEvent(event)
    }
  }
}
