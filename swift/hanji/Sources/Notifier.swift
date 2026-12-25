import AppKit
import UserNotifications

struct NotificationToGive: Equatable {
  let number: UInt32
  let title: String
  let subtitle: String
  let text: String

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    title = try reader.text()
    subtitle = try reader.text()
    text = try reader.text()
  }

  var content: UNNotificationContent {
    let content = UNMutableNotificationContent()
    content.title = title
    content.subtitle = subtitle
    content.body = text
    return content
  }
}

enum Allowed: UInt8 {
  case undecided = 0
  case nothing
  case notifications
  case notificationsAndMarks
}

func whatIsAllowed(by person: UNAuthorizationStatus, marks: UNNotificationSetting) -> Allowed {
  if person == .notDetermined {
    return .undecided
  }
  if person == .denied {
    return .nothing
  }
  return marks == .enabled ? .notificationsAndMarks : .notifications
}

let waysToShowInFront: UNNotificationPresentationOptions = [.banner, .list]

@MainActor
protocol Notifier {
  func join(_ talk: Talk)
  func tellWhatIsAllowed()
  func askForPermission()
  func give(_ notification: NotificationToGive)
  func takeAway(_ number: UInt32)
  func takeEverythingAway()
}

final class NotifierOfMacOS: NSObject, Notifier, UNUserNotificationCenterDelegate {
  private let center = UNUserNotificationCenter.current()
  private var talk: Talk?

  override init() {
    super.init()
    center.delegate = self
  }

  func join(_ talk: Talk) {
    self.talk = talk
  }

  @objc func tellWhatIsAllowed() {
    center.getNotificationSettings { @Sendable settings in
      let allowed = whatIsAllowed(by: settings.authorizationStatus, marks: settings.badgeSetting)
      self.performSelector(
        onMainThread: #selector(self.tellThatIsAllowed(_:)),
        with: NSNumber(value: allowed.rawValue), waitUntilDone: false)
    }
  }

  @objc private func tellThatIsAllowed(_ value: NSNumber) {
    if let allowed = Allowed(rawValue: value.uint8Value) {
      talk?.tell(.allowed(allowed))
    }
  }

  func askForPermission() {
    center.requestAuthorization(options: [.alert, .badge]) { @Sendable _, _ in
      self.performSelector(
        onMainThread: #selector(self.tellWhatIsAllowed), with: nil, waitUntilDone: false)
    }
  }

  func give(_ notification: NotificationToGive) {
    let number = notification.number
    let request = UNNotificationRequest(
      identifier: String(number), content: notification.content, trigger: nil)
    center.add(request) { @Sendable failure in
      let told = failure == nil ? #selector(self.tellOfAGiven(_:)) : #selector(self.tellOfALost(_:))
      self.performSelector(
        onMainThread: told, with: NSNumber(value: number), waitUntilDone: false)
    }
  }

  @objc private func tellOfAGiven(_ number: NSNumber) {
    talk?.tell(.notificationGiven(Answer(number: number.uint32Value, done: true)))
  }

  @objc private func tellOfALost(_ number: NSNumber) {
    talk?.tell(.notificationGiven(Answer(number: number.uint32Value, done: false)))
  }

  func takeAway(_ number: UInt32) {
    let identifiers = [String(number)]
    center.removePendingNotificationRequests(withIdentifiers: identifiers)
    center.removeDeliveredNotifications(withIdentifiers: identifiers)
  }

  func takeEverythingAway() {
    center.removeAllPendingNotificationRequests()
    center.removeAllDeliveredNotifications()
  }

  nonisolated func userNotificationCenter(
    _ center: UNUserNotificationCenter, willPresent notification: UNNotification,
    withCompletionHandler show: @escaping (UNNotificationPresentationOptions) -> Void
  ) {
    show(waysToShowInFront)
  }

  nonisolated func userNotificationCenter(
    _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
    withCompletionHandler end: @escaping () -> Void
  ) {
    performSelector(
      onMainThread: #selector(tellOfAClick(_:)), with: response.notification.request.identifier,
      waitUntilDone: false)
    end()
  }

  @objc private func tellOfAClick(_ identifier: String) {
    if let number = UInt32(identifier) {
      talk?.tell(.notificationClicked(number))
    }
  }
}
