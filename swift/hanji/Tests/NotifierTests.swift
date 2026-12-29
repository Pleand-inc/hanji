import AppKit
import UserNotifications

final class MadeUpNotifier: NSObject, Notifier {
  var allowed: Allowed = .undecided
  private(set) var requests = 0
  private(set) var shown: [UInt32: NotificationToGive] = [:]
  private var talk: Talk?

  func join(_ talk: Talk) {
    self.talk = talk
  }

  func tellWhatIsAllowed() {
    talk?.tell(.allowed(allowed))
  }

  func askForPermission() {
    requests += 1
  }

  func give(_ notification: NotificationToGive) {
    shown[notification.number] = notification
  }

  func takeAway(_ number: UInt32) {
    shown[number] = nil
  }

  func takeEverythingAway() {
    shown = [:]
  }
}

private func givenOfATab(_ number: UInt32) throws(TestFailure) -> NotificationToGive {
  let giving = try order(19) { writer in
    writer.put(number)
    writer.put("결제")
    writer.put("payment")
    writer.put("허락 필요")
  }
  guard case .giveNotification(let notification) = giving else {
    throw .missing("the notification of the order")
  }
  return notification
}

private func numbered(_ kind: UInt8, _ number: UInt32) throws(TestFailure) -> FromApp {
  try order(kind) { $0.put(number) }
}

@MainActor
private func sideOfTwoCalls() throws(TestFailure) -> (side: OtherSide, notifier: MadeUpNotifier) {
  let notifier = MadeUpNotifier()
  let side = try OtherSide(notifier: notifier)
  for number: UInt32 in [1, 2] {
    side.desk.carryOut(.giveNotification(try givenOfATab(number)))
  }
  side.desk.carryOut(try numbered(21, 2))
  try expect(notifier.shown.keys.sorted(), is: [1, 2])
  try expect(NSApplication.shared.dockTile.badgeLabel, is: "2")
  return (side, notifier)
}

@MainActor
let testsOfNotifications = [
  Test("The notification of an agent that waits for a permission") { () throws(TestFailure) in
    let content = try givenOfATab(7).content
    try expect([content.title, content.subtitle, content.body], is: ["결제", "payment", "허락 필요"])
    try expect(content.sound == nil, "it has no sound")
  },
  Test("A notification that arrives while hanji is in front") { () throws(TestFailure) in
    try expect(waysToShowInFront.contains(.banner), "it is shown as a banner")
    try expect(!waysToShowInFront.contains(.sound), "it has no sound")
  },
  Test("What macOS allows") { () throws(TestFailure) in
    try expect(whatIsAllowed(by: .notDetermined, marks: .notSupported), is: .undecided)
    try expect(whatIsAllowed(by: .denied, marks: .enabled), is: .nothing)
    try expect(whatIsAllowed(by: .authorized, marks: .disabled), is: .notifications)
    try expect(whatIsAllowed(by: .authorized, marks: .enabled), is: .notificationsAndMarks)
  },
  Test("The app asks what is allowed and for the permission") { () throws(TestFailure) in
    let notifier = MadeUpNotifier()
    let side = try OtherSide(notifier: notifier)
    notifier.allowed = .notifications
    side.desk.carryOut(try order(17) { _ in })
    try side.expectTold([.allowed(.notifications)])
    side.desk.carryOut(try order(18) { _ in })
    try expect(notifier.requests, is: 1)
  },
  Test("Nothing is allowed to a hanji outside a bundle") { () throws(TestFailure) in
    let side = try OtherSide(notifier: nil)
    side.desk.carryOut(try order(17) { _ in })
    try side.expectTold([.allowed(.nothing)])
  },
  Test("A call ends") { () throws(TestFailure) in
    let (side, notifier) = try sideOfTwoCalls()
    side.desk.carryOut(try numbered(20, 1))
    try expect(notifier.shown.keys.sorted(), is: [2])
    side.desk.carryOut(try numbered(21, 0))
    try expect(NSApplication.shared.dockTile.badgeLabel, is: nil)
  },
  Test("The app is quit") { () throws(TestFailure) in
    let quits: [@MainActor (Desk) -> Void] = [
      { $0.end(.appEnded) },
      { $0.applicationWillTerminate(Notification(name: NSApplication.willTerminateNotification)) },
    ]
    for quit in quits {
      let (side, notifier) = try sideOfTwoCalls()
      quit(side.desk)
      try expect(notifier.shown.isEmpty, "both notifications are taken away")
      try expect(NSApplication.shared.dockTile.badgeLabel, is: nil)
    }
  },
  Test("The app before ended without quitting") { () throws(TestFailure) in
    let notifier = MadeUpNotifier()
    notifier.give(try givenOfATab(1))
    let side = try OtherSide(notifier: notifier)
    try expect(side.desk.ending == nil, "the window is there")
    try expect(notifier.shown.isEmpty, "the notification that it left is taken away")
  },
]
