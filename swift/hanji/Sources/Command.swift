import AppKit

enum CommandFailure: Error {
  case drawTakesTwoFilesAndAScale
  case buildWithoutAVersion
}

enum Command: Equatable {
  case window(arguments: [String])
  case version
  case draw(DrawOrder)
  case forTheApp([String])

  init(_ arguments: [String]) throws(CommandFailure) {
    switch arguments.first {
    case nil, argumentForTheDefaultConfiguration:
      self = .window(arguments: arguments)
    case argumentForTheVersion:
      self = .version
    case "--draw":
      guard arguments.count == 4, let scale = Double(arguments[3]), scale > 0 else {
        throw .drawTakesTwoFilesAndAScale
      }
      self = .draw(DrawOrder(messages: arguments[1], image: arguments[2], scale: scale))
    default:
      self = .forTheApp(arguments)
    }
  }
}

struct Build {
  let version: String
  let commit: String

  init(version: String, commit: String) {
    self.version = version
    self.commit = commit
  }

  init?(of bundle: Bundle) {
    guard
      let version = bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String,
      let commit = bundle.object(forInfoDictionaryKey: "HanjiCommit") as? String
    else {
      return nil
    }
    self.init(version: version, commit: commit)
  }

  func versionLine(of program: String) -> String {
    "\(program) \(version) \(commit)"
  }
}

func versionLine(of bundle: Bundle) throws(CommandFailure) -> String {
  guard let build = Build(of: bundle) else {
    throw .buildWithoutAVersion
  }
  return build.versionLine(of: "hanji")
}

struct OnlyOneApp {
  let identifier: String

  var startedAgain: Notification.Name {
    Notification.Name("\(identifier).started-again")
  }

  var startedWithTheDefaultConfiguration: Notification.Name {
    Notification.Name("\(identifier).started-with-the-default-configuration")
  }

  func appThatRuns() -> NSRunningApplication? {
    let own = NSRunningApplication.current
    return NSRunningApplication.runningApplications(withBundleIdentifier: identifier).first {
      $0 != own
        && ($0.isFinishedLaunching || $0.processIdentifier < own.processIdentifier)
    }
  }

  func handOver(to running: NSRunningApplication, _ arguments: [String]) -> Bool {
    DistributedNotificationCenter.default().postNotificationName(
      arguments.contains(argumentForTheDefaultConfiguration)
        ? startedWithTheDefaultConfiguration : startedAgain,
      object: nil, userInfo: nil, deliverImmediately: true)
    return running.activate(options: [.activateAllWindows])
  }

  @MainActor
  func tell(_ desk: Desk) {
    let center = DistributedNotificationCenter.default()
    center.addObserver(
      desk, selector: #selector(Desk.startedAgain(_:)), name: startedAgain, object: nil)
    center.addObserver(
      desk, selector: #selector(Desk.startedAgainWithTheDefaultConfiguration(_:)),
      name: startedWithTheDefaultConfiguration, object: nil)
  }
}
