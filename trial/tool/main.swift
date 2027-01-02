import AppKit
import Carbon
import CoreServices

let words = CommandLine.arguments

nonisolated var source: CGEventSource? { CGEventSource(stateID: .hidSystemState) }

func post(_ code: CGKeyCode, _ isDown: Bool, _ flags: CGEventFlags, isARepeat: Bool = false) {
  let event = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: isDown)
  event?.flags = flags
  event?.setIntegerValueField(.keyboardEventAutorepeat, value: isARepeat ? 1 : 0)
  event?.post(tap: .cghidEventTap)
}

func flagsNamed(_ letters: String) -> CGEventFlags {
  let names: [Character: CGEventFlags] = [
    "c": .maskControl, "o": .maskAlternate, "m": .maskCommand, "s": .maskShift,
    "f": .maskSecondaryFn,
  ]
  return letters.reduce(into: []) { $0.formUnion(names[$1] ?? []) }
}

func windows() -> String {
  let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
  let ours = all.filter { ($0[kCGWindowOwnerName as String] as? String)?.hasPrefix("hanji") == true }
  return ours.map { one in
    let layer = one[kCGWindowLayer as String] as? Int ?? -1
    let owner = one[kCGWindowOwnerName as String] as? String ?? "-"
    let bounds = one[kCGWindowBounds as String] as? [String: Double] ?? [:]
    let size = "\(Int(bounds["Width"] ?? 0))x\(Int(bounds["Height"] ?? 0))"
    return "\(owner)@\(layer) \(size)"
  }.joined(separator: ", ")
}

switch words[1] {
case "press":
  let code = CGKeyCode(words[2]) ?? 0
  let flags = flagsNamed(words[3])
  post(code, true, flags)
  usleep(40_000)
  post(code, false, flags)
case "hold":
  let code = CGKeyCode(words[2]) ?? 0
  let flags = flagsNamed(words[3])
  let isLetGoFirst = words[4] == "modifiers-first"
  post(code, true, flags)
  usleep(400_000)
  if isLetGoFirst {
    for modifier: CGKeyCode in [59, 58] {
      let event = CGEvent(keyboardEventSource: source, virtualKey: modifier, keyDown: false)
      event?.type = .flagsChanged
      event?.flags = []
      event?.post(tap: .cghidEventTap)
      usleep(20_000)
    }
  }
  for _ in 0..<6 {
    post(code, true, isLetGoFirst ? [] : flags, isARepeat: true)
    usleep(90_000)
  }
  print("before the release: \(windows())")
  post(code, false, isLetGoFirst ? [] : flags)
case "type":
  for letter in words[2] {
    for isDown in [true, false] {
      let event = CGEvent(keyboardEventSource: source, virtualKey: letter == "\n" ? 36 : 0, keyDown: isDown)
      event?.flags = []
      if letter != "\n" {
        let units = Array(String(letter).utf16)
        event?.keyboardSetUnicodeString(stringLength: units.count, unicodeString: units)
      }
      event?.post(tap: .cghidEventTap)
      usleep(12_000)
    }
  }
case "look":
  let front = NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? "-"
  print("front \(front); windows \(windows())")
case "notify":
  DistributedNotificationCenter.default().postNotificationName(
    Notification.Name(words[2]), object: nil, userInfo: nil, deliverImmediately: true)
  RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.3))
case "cursor":
  let shown = NSCursor.currentSystem
  let known: [(String, NSCursor)] = [("arrow", .arrow), ("hand", .pointingHand), ("text", .iBeam)]
  let name = known.first { $0.1.image.size == shown?.image.size && $0.1.hotSpot == shown?.hotSpot }?.0
  let facts = shown.map { "\($0.image.size.width)x\($0.image.size.height) at \($0.hotSpot)" } ?? "none"
  print("\(name ?? "another (\(facts))") at \(Int(NSEvent.mouseLocation.x)) \(Int(NSEvent.mouseLocation.y))")
case "register":
  let place = URL(filePath: words[2])
  let begun = Date()
  let status = LSRegisterURL(place as CFURL, true)
  let registered = Date()
  NSUpdateDynamicServices()
  let ms = { (from: Date, to: Date) in Int(to.timeIntervalSince(from) * 1000) }
  print("status \(status), register \(ms(begun, registered)) ms, update \(ms(registered, Date())) ms")
case "find", "disclose", "list", "push", "text":
  func value(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var found: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, name as CFString, &found) == .success ? found : nil
  }
  func text(_ element: AXUIElement) -> String {
    [kAXTitleAttribute, kAXValueAttribute, kAXDescriptionAttribute]
      .compactMap { value(element, $0) as? String }.joined(separator: " / ")
  }
  func middle(_ element: AXUIElement) -> String {
    guard let place = value(element, kAXPositionAttribute), let size = value(element, kAXSizeAttribute) else {
      return "0 0"
    }
    var point = CGPoint.zero
    var extent = CGSize.zero
    AXValueGetValue(place as! AXValue, .cgPoint, &point)
    AXValueGetValue(size as! AXValue, .cgSize, &extent)
    return "\(Int(point.x + extent.width / 2)) \(Int(point.y + extent.height / 2))"
  }
  func walk(_ element: AXUIElement, _ depth: Int, _ see: (AXUIElement, Int) -> Void) {
    see(element, depth)
    guard depth < 30 else { return }
    for child in value(element, kAXChildrenAttribute) as? [AXUIElement] ?? [] {
      walk(child, depth + 1, see)
    }
  }
  let app = NSWorkspace.shared.runningApplications.first {
    $0.localizedName == words[2] || $0.bundleIdentifier == words[2]
  }
  guard let app else { print("no app"); exit(1) }
  let root = AXUIElementCreateApplication(app.processIdentifier)
  for window in value(root, kAXWindowsAttribute) as? [AXUIElement] ?? [] {
    walk(window, 0) { element, depth in
      let role = value(element, kAXRoleAttribute) as? String ?? ""
      switch words[1] {
      case "list":
        print("\(depth) \(role) \(middle(element)) \(text(element))")
      case "text":
        if role == "AXTextArea" {
          let all = value(element, kAXValueAttribute) as? String ?? ""
          let end = all.split(separator: "\n").filter { !$0.allSatisfy(\.isWhitespace) }.suffix(2)
          print("text: \(end.joined(separator: " | ").suffix(90))")
        }
      case "find":
        if text(element).contains(words[3]) { print("\(middle(element)) \(role) \(text(element))") }
      case "push":
        if role == "AXButton", text(element).contains(words[3]) {
          print("pushed \(AXUIElementPerformAction(element, kAXPressAction as CFString).rawValue) \(middle(element))")
        }
      default:
        if role == "AXRow", value(element, "AXDisclosing") as? Bool == false {
          var all = ""
          walk(element, 20) { inner, _ in all += text(inner) }
          if all.contains(words[3]) {
            print("disclosed \(AXUIElementSetAttributeValue(element, "AXDisclosing" as CFString, kCFBooleanTrue).rawValue)")
          }
        }
      }
    }
  }
case "serve":
  let board = NSPasteboard.withUniqueName()
  print("served: \(NSPerformService("hanji 빠른 터미널 열기", board))")
case "double":
  let place = CGPoint(x: Double(words[2]) ?? 0, y: Double(words[3]) ?? 0)
  for count: Int64 in [1, 2] {
    for type: CGEventType in [.leftMouseDown, .leftMouseUp] {
      let event = CGEvent(
        mouseEventSource: source, mouseType: type, mouseCursorPosition: place, mouseButton: .left)
      event?.setIntegerValueField(.mouseEventClickState, value: count)
      event?.post(tap: .cghidEventTap)
      usleep(40_000)
    }
  }
case "click":
  let place = CGPoint(x: Double(words[2]) ?? 0, y: Double(words[3]) ?? 0)
  for type: CGEventType in [.leftMouseDown, .leftMouseUp] {
    CGEvent(mouseEventSource: source, mouseType: type, mouseCursorPosition: place, mouseButton: .left)?
      .post(tap: .cghidEventTap)
    usleep(60_000)
  }
case "scroll":
  let place = CGPoint(x: Double(words[2]) ?? 0, y: Double(words[3]) ?? 0)
  CGEvent(mouseEventSource: source, mouseType: .mouseMoved, mouseCursorPosition: place, mouseButton: .left)?
    .post(tap: .cghidEventTap)
  usleep(100_000)
  let whole = Int32(words[4]) ?? 0
  for _ in 0..<10 {
    let event = CGEvent(
      scrollWheelEvent2Source: source, units: .pixel, wheelCount: 1, wheel1: whole / 10, wheel2: 0, wheel3: 0)
    event?.location = place
    event?.post(tap: .cghidEventTap)
    usleep(30_000)
  }
case "resize":
  let app = NSWorkspace.shared.runningApplications.first { $0.bundleIdentifier == words[2] }
  guard let app else { print("no app"); exit(1) }
  var found: CFTypeRef?
  let root = AXUIElementCreateApplication(app.processIdentifier)
  AXUIElementCopyAttributeValue(root, kAXWindowsAttribute as CFString, &found)
  var extent = CGSize(width: Double(words[3]) ?? 0, height: Double(words[4]) ?? 0)
  for window in found as? [AXUIElement] ?? [] {
    guard let size = AXValueCreate(.cgSize, &extent) else { continue }
    print("resized \(AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, size).rawValue)")
  }
  print(windows())
case "sources":
  let all = TISCreateInputSourceList(nil, false)?.takeRetainedValue() as? [TISInputSource] ?? []
  for one in all {
    guard let held = TISGetInputSourceProperty(one, kTISPropertyInputSourceID) else { continue }
    print(Unmanaged<CFString>.fromOpaque(held).takeUnretainedValue())
  }
case "source":
  func sources(_ key: CFString, _ value: String) -> [TISInputSource] {
    let filter = [key as String: value] as CFDictionary
    return TISCreateInputSourceList(filter, true)?.takeRetainedValue() as? [TISInputSource] ?? []
  }
  let enabled = (sources(kTISPropertyBundleID, words[2]) + sources(kTISPropertyInputSourceID, words[3]))
    .map { TISEnableInputSource($0) }
  RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.5))
  let selected = sources(kTISPropertyInputSourceID, words[3]).map { TISSelectInputSource($0) }
  print("enabled \(enabled), selected \(selected)")
default:
  exit(2)
}
RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.05))
