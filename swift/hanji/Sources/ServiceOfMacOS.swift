import AppKit

struct KeyOfTheService {
  let sign: String
  let flags: NSEvent.ModifierFlags

  init?(written: String) {
    let flagsOfTheSigns: [Character: NSEvent.ModifierFlags] = [
      "@": .command, "~": .option, "^": .control, "$": .shift,
    ]
    guard let last = written.last else {
      return nil
    }
    sign = last.lowercased()
    flags = written.dropLast().reduce(into: []) { flags, sign in
      flags.formUnion(flagsOfTheSigns[sign] ?? [])
    }
  }

  func isPressed(by event: NSEvent) -> Bool {
    let held = event.modifierFlags.intersection([.command, .option, .control, .shift])
    let signs = [
      event.charactersIgnoringModifiers?.lowercased(), KeyLetters(of: event).latin(with: held),
    ]
    return held == flags && signs.contains(sign)
  }
}

enum ServiceFailure: Error {
  case programNotRead(any Error)
  case programOffersNothing
}

private struct ProgramOfAService: Decodable {
  struct Service: Decodable {
    let message: String
    let names: [String: String]

    enum CodingKeys: String, CodingKey {
      case message = "NSMessage"
      case names = "NSMenuItem"
    }
  }

  let identifier: String
  let services: [Service]

  enum CodingKeys: String, CodingKey {
    case identifier = "CFBundleIdentifier"
    case services = "NSServices"
  }

  init(at place: URL) throws(ServiceFailure) {
    do {
      let list = try Data(contentsOf: place.appending(path: "Contents/Info.plist"))
      self = try PropertyListDecoder().decode(Self.self, from: list)
    } catch {
      throw .programNotRead(error)
    }
  }

  var entryInTheSettings: String? {
    guard let service = services.first, let name = service.names["default"] else {
      return nil
    }
    return "\(identifier) - \(name) - \(service.message)"
  }
}

struct ServiceOfMacOS {
  private let identifier: String
  private let place: URL
  private let entry: String

  init(of app: URL, named identifier: String) throws(ServiceFailure) {
    self.identifier = identifier
    place = app.appending(path: "Contents/Helpers/hanji-service.app")
    guard let entry = try ProgramOfAService(at: place).entryInTheSettings else {
      throw .programOffersNothing
    }
    self.entry = entry
  }

  func offer() -> OSStatus {
    let status = LSRegisterURL(place as CFURL, true)
    NSUpdateDynamicServices()
    return status
  }

  @MainActor
  func tell(_ quickTerminal: QuickTerminal) {
    DistributedNotificationCenter.default().addObserver(
      quickTerminal, selector: #selector(QuickTerminal.press),
      name: Notification.Name("\(identifier).quick-terminal"), object: nil)
  }

  func key() -> KeyOfTheService? {
    let settings = UserDefaults(suiteName: "pbs")?.dictionary(forKey: "NSServicesStatus")
    let own = settings?[entry] as? NSDictionary
    let written = own?["key_equivalent"] as? String
    return written.flatMap(KeyOfTheService.init(written:))
  }
}
