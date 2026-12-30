import AppKit

private let hanji = "kr.co.salesmaker.hanji"

@MainActor
final class Service: NSObject {
  private var hanjiRuns: Bool {
    !NSRunningApplication.runningApplications(withBundleIdentifier: hanji).isEmpty
  }

  func watchForTheEndOfHanji() {
    NSWorkspace.shared.notificationCenter.addObserver(
      self, selector: #selector(anAppEnded),
      name: NSWorkspace.didTerminateApplicationNotification, object: nil)
  }

  @objc func quickTerminal(
    _ board: NSPasteboard, userData: String, error: AutoreleasingUnsafeMutablePointer<NSString>
  ) {
    guard hanjiRuns else {
      perform(#selector(end), with: nil, afterDelay: 0)
      return
    }
    DistributedNotificationCenter.default().postNotificationName(
      Notification.Name("\(hanji).quick-terminal"), object: nil, userInfo: nil,
      deliverImmediately: true)
  }

  @objc private func anAppEnded(_ notification: Notification) {
    let ended = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
    if ended?.bundleIdentifier == hanji {
      end()
    }
  }

  @objc private func end() {
    NSApplication.shared.terminate(nil)
  }
}
