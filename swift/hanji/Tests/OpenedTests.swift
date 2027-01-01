import AppKit

private func menuOfFolders() throws(TestFailure) -> MenuToOpen {
  let opening = try order(14) { writer in
    writer.put(UInt32(7))
    writer.put(CGFloat(12))
    writer.put(CGFloat(34))
    writer.put(UInt16(4))
    writer.put(UInt8(3))
    writer.put("다른 폴더에서 새 탭")
    writer.put(UInt8(2))
    writer.put("~/결제")
    writer.put(UInt8(1))
    writer.put(UInt8(2))
    writer.put("다른 폴더…")
  }
  guard case .openMenu(let menu) = opening else {
    throw .missing("the menu of the order")
  }
  return menu
}

private func panelOfAFolder() throws(TestFailure) -> FolderPanelToOpen {
  let opening = try order(15) { writer in
    writer.put(UInt32(7))
    writer.put("탭을 열 폴더를 고르세요")
    writer.put("열기")
    writer.put("/Applications")
  }
  guard case .openFolderPanel(let panel) = opening else {
    throw .missing("the folder panel of the order")
  }
  return panel
}

@MainActor
let testsOfWhatOpens = [
  Test("The menu of a command") { () throws(TestFailure) in
    let facts = try menuOfFolders()
    try expect(facts.place, is: CGPoint(x: 12, y: 34))
    let opened = try present(try OtherSide().desk.opened, "what opens menus")
    let menu = opened.menuOfTheLines(facts.lines)
    try expect(menu.items.map(\.isSeparatorItem), is: [false, false, true, false])
    try expect(menu.items.map(\.isSectionHeader), is: [true, false, false, false])
    try expect(
      [0, 1, 3].map { menu.items[$0].title }, is: ["다른 폴더에서 새 탭", "~/결제", "다른 폴더…"])
    try expect(menu.items[1].isEnabled && menu.items[3].isEnabled, "its items are enabled")
    menu.performActionForItem(at: 0)
    try expect(opened.chosenLine, is: nil)
    menu.performActionForItem(at: 3)
    try expect(opened.chosenLine, is: 3)
  },
  Test("The folder panel") { () throws(TestFailure) in
    let panel = folderPanel(try panelOfAFolder())
    try expect(panel.canChooseDirectories && !panel.canChooseFiles, "it takes folders alone")
    try expect(!panel.allowsMultipleSelection, "it takes one folder")
    try expect([panel.message, panel.prompt], is: ["탭을 열 폴더를 고르세요", "열기"])
    try expect(panel.directoryURL?.lastPathComponent, is: "Applications")
  },
  Test("A font is chosen") { () throws(TestFailure) in
    let families = familiesOfOneWidth()
    try expect(families.contains("Menlo") && families.contains("Monaco"), "both are offered")
    try expect(!families.contains("Helvetica"), "a font of several widths is not")
    let side = try OtherSide()
    side.desk.carryOut(try order(22) { _ in })
    try side.expectTold([.fontsOfOneWidth(families)])
  },
  Test("The file of the configuration") { () throws(TestFailure) in
    let opening = try order(23) { $0.put("/Users/person/.config/hanji/init.scm") }
    guard case .openAsPlainText(let path) = opening else {
      throw .missing("the file of the order")
    }
    try expect(path, is: "/Users/person/.config/hanji/init.scm")
  },
]
