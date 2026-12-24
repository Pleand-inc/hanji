import AppKit

private let titleOfQuitting = "종료"

@MainActor
func menuBar(_ menus: [MenuFacts], for desk: Desk) -> NSMenu {
  let bar = NSMenu()
  for facts in menus {
    let menu = NSMenu(title: facts.title)
    menu.autoenablesItems = false
    for line in facts.lines {
      switch line {
      case .separator: menu.addItem(.separator())
      case .entry(let entry): menu.addItem(item(entry, for: desk))
      }
    }
    add(menu, to: bar)
  }
  return bar
}

@MainActor
func menuBarWithoutTheApp() -> NSMenu {
  let bar = NSMenu()
  let menu = NSMenu()
  menu.addItem(
    NSMenuItem(
      title: titleOfQuitting, action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"))
  add(menu, to: bar)
  return bar
}

@MainActor
private func add(_ menu: NSMenu, to bar: NSMenu) {
  let place = NSMenuItem()
  place.submenu = menu
  bar.addItem(place)
}

@MainActor
private func item(_ entry: MenuEntry, for desk: Desk) -> NSMenuItem {
  let item = NSMenuItem(
    title: entry.title, action: #selector(Desk.choose(_:)), keyEquivalent: entry.key)
  item.keyEquivalentModifierMask = NSEvent.ModifierFlags(rawValue: UInt(entry.flags))
  item.target = desk
  item.tag = Int(entry.number)
  item.state = entry.isChecked ? .on : .off
  item.isEnabled = entry.isEnabled
  return item
}
