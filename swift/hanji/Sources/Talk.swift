import Foundation

enum Ending: Error {
  case appEnded
  case notTold(any Error)
  case notUnderstood(Malformed)
}

@MainActor
final class Talk: NSObject {
  private let reading: FileHandle
  private let writing: FileHandle
  private var incoming = Incoming()
  private var desk: Desk?

  init(reading: FileHandle, writing: FileHandle) {
    self.reading = reading
    self.writing = writing
  }

  func begin(with desk: Desk) {
    self.desk = desk
    NotificationCenter.default.addObserver(
      self, selector: #selector(arrived(_:)), name: .NSFileHandleDataAvailable, object: reading)
    waitForMore()
  }

  func leave() {
    NotificationCenter.default.removeObserver(self)
    desk = nil
  }

  private func waitForMore() {
    reading.waitForDataInBackgroundAndNotify(forModes: [.default, .eventTracking, .modalPanel])
  }

  func tell(_ message: ToApp) {
    do {
      try writing.write(contentsOf: message.message.bytes)
    } catch {
      desk?.end(.notTold(error))
    }
  }

  @objc private func arrived(_ notification: Notification) {
    let bytes = reading.availableData
    guard !bytes.isEmpty else {
      desk?.end(.appEnded)
      return
    }
    incoming.add(bytes)
    do throws(Malformed) {
      while let message = try incoming.next() {
        desk?.carryOut(try FromApp(message))
      }
    } catch {
      desk?.end(.notUnderstood(error))
      return
    }
    waitForMore()
  }
}
