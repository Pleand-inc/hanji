import AppKit

private let plain = Style(bold: false, italic: false)
private let bold = Style(bold: true, italic: false)
private let italic = Style(bold: false, italic: true)
private let boldItalic = Style(bold: true, italic: true)
private let underlines: [LineKind] = [.straight, .double, .curly, .dotted, .dashed]
private let placeOfAButton = CGRect(x: 10, y: 0, width: 48, height: 20)

@MainActor
private func underlined(_ kind: LineKind?, _ color: UInt32, _ row: Row) throws(TestFailure)
  -> Picked
{
  let cell = Fontset().cell
  var sheet = Sheet(
    cell.points(row.letters.count * cell.width), cell.points(cell.height))
  sheet.cells(row)
  if let kind {
    sheet.line(kind, cells: UInt16(row.letters.count), color: color)
  }
  return try picked(sheet)
}

@MainActor
private func inTheMiddleOfThreeRows(_ text: String, _ fonts: Fontset) throws(TestFailure)
  -> Picked
{
  let cell = fonts.cell
  let row = Row(text)
  let cells = row.letters.reduce(0) { $0 + $1.cells }
  var sheet = Sheet(cell.points(cells * cell.width), cell.points(3 * cell.height))
  sheet.cells(row.with { $0.place.y = cell.points(cell.height) })
  return try picked(sheet, fonts)
}

@MainActor
private func label(_ text: String, _ style: Style) throws(TestFailure) -> Picked {
  var sheet = Sheet(60, 20)
  sheet.item(5) { item in
    item.put(box: CGRect(x: 0, y: 0, width: 60, height: 20))
    item.put(look: (true, style.bold, 14))
    item.put(TextAlign.start.rawValue)
    item.put(color: white)
    item.put(text)
  }
  return try picked(sheet, Fontset(families: ["Monaco", "Apple SD Gothic Neo"]))
}

@MainActor
let testsOfGlyphs = [
  Test("A Hangul syllable among Latin letters") { () throws(TestFailure) in
    let width = Fontset().cell.width
    let ink = Set(try picked(Row("a한b")).columnsWithInk().map { $0 / width })
    try expect(ink, is: [0, 1, 2, 3])
    let alone = Row(letters: [(" ", 1), ("한", 2), (" ", 1)])
    try expect(Set(try picked(alone).columnsWithInk().map { $0 / width }), is: [1, 2])
  },
  Test("A glyph that is wider than its cells") { () throws(TestFailure) in
    let width = Fontset().cell.width
    let picture = try picked(Row(letters: [("🙂", 1), (" ", 1), ("b", 1)]))
    try expect(Set(picture.columnsWithInk().map { $0 / width }), is: [0, 2])
    let inOneCell = try picked(Row(letters: [("🙂", 1)])).rowsWithInk().count
    let inTwoCells = try picked(Row(letters: [("🙂", 2)])).rowsWithInk().count
    try expect(
      inOneCell > 0 && inOneCell * 10 < inTwoCells * 7,
      "\(inOneCell) rows in one cell and \(inTwoCells) in two: the whole glyph is smaller")
    let next = try picked(Row(letters: [("🙂", 1), ("b", 1)]))
    let alone = try picked(Row(" b"))
    try expect(areAlike(next, alone, in: width..<2 * width), "b is drawn in the next column")
  },
  Test("A glyph that is narrower than its cells") { () throws(TestFailure) in
    let picture = try picked(Row("한"))
    let ink = picture.columnsWithInk()
    let left = try present(ink.first, "the ink of the syllable")
    let right = picture.width - 1 - (try present(ink.last, "the ink of the syllable"))
    try expect(left > 0 && abs(left - right) <= 4, "\(left) pixels at the left, \(right) right")
  },
  Test("A wide glyph fills its cells or its row") { () throws(TestFailure) in
    for families in [["Menlo", "Apple SD Gothic Neo"], ["Monaco", "AppleGothic"]] {
      for size in [CGFloat(12), 14, 20] {
        for scale in [CGFloat(1), 2] {
          let fonts = Fontset(families: families, size: size, scale: scale)
          let cell = fonts.cell
          let ink = try inTheMiddleOfThreeRows("뷁", fonts)
          let of = "\(families) at \(size) and \(scale)"
          let columns = ink.columnsWithInk()
          try expect(columns.count * 10 > 7 * 2 * cell.width, "\(columns.count) columns: \(of)")
          let rows = ink.rowsWithInk().map { $0 / cell.height }
          try expect(rows.allSatisfy { $0 == 1 }, "the ink stays in its row: \(of)")
        }
      }
    }
  },
  Test("The size of a glyph follows from its cells and its row") { () throws(TestFailure) in
    let cell = CellSize(width: 8, height: 32, baseline: 20, scale: 1)
    let cases: [(width: CGFloat, cells: Int, size: CGFloat, fitting: Fitting)] = [
      (16, 1, 16, Fitting(scaling: 0.5, offset: 0, lowering: 0)),
      (4, 1, 16, .asItIs),
      (4, 1, 64, .asItIs),
      (9, 1, 16, .asItIs),
      (16, 2, 16, .asItIs),
      (12.8, 2, 16, Fitting(scaling: 1.25, offset: 0, lowering: 0)),
      (8, 2, 25.6, Fitting(scaling: 1.25, offset: 3, lowering: 8)),
      (8, 2, 64, Fitting(scaling: 0.5, offset: 6, lowering: 8)),
    ]
    for one in cases {
      try expect(cell.fitting(one.width, cells: one.cells, size: one.size), is: one.fitting)
    }
    let low = CellSize(width: 8, height: 32, baseline: 31, scale: 1)
    try expect(
      low.fitting(8, cells: 2, size: 25.6), is: Fitting(scaling: 1.25, offset: 3, lowering: -3))
  },
  Test("A character of several code points") { () throws(TestFailure) in
    let accented = try picked(Row(letters: [("e\u{301}", 1)]))
    try expect(accented.pixels != (try picked(Row("e"))).pixels, "the accent is drawn")
    let farmer = try picked(Row(letters: [("\u{1F9D1}\u{200D}\u{1F33E}", 2), (" ", 2)]))
    let person = try picked(Row(letters: [("\u{1F9D1}", 2), (" ", 2)]))
    try expect(farmer.pixels != person.pixels, "the farmer is one picture")
    let width = Fontset().cell.width
    try expect(farmer.columnsWithInk().allSatisfy { $0 < 2 * width }, "in two cells")
  },
  Test("Hangul comes from the second family") { () throws(TestFailure) in
    let fonts = Fonts(families: ["Monaco", "Apple SD Gothic Neo"], size: 14)
    try expect(fonts.face(for: "l", plain).font.familyName, is: "Monaco")
    try expect(fonts.face(for: "한", plain).font.familyName, is: "Apple SD Gothic Neo")
  },
  Test("No named family has the character") { () throws(TestFailure) in
    let pixels = Set(try picked(Row("🙂")).pixels)
    try expect(
      pixels.contains { Int($0.red) > Int($0.blue) + 40 }, "the emoji is drawn in its colours")
  },
  Test("No family is described") { () throws(TestFailure) in
    let fonts = Fonts(families: [], size: sizeWithoutASetting)
    try expect(fonts.names, is: ["Menlo", "Apple SD Gothic Neo"])
    for (text, family) in [("l", "Menlo"), ("s", "Menlo"), ("한", "Apple SD Gothic Neo")] {
      let font = fonts.face(for: text, plain).font
      try expect(font.familyName, is: family)
      try expect(font.pointSize, is: 14)
    }
  },
  Test("No described family is installed") { () throws(TestFailure) in
    let fonts = Fonts(families: ["No Family Of This Name"], size: 14)
    try expect(fonts.names, is: ["Menlo", "Apple SD Gothic Neo"])
  },
  Test("A family is described without a size") { () throws(TestFailure) in
    try expect(sizeWithoutASetting, is: 14)
  },
  Test("A named family is not installed") { () throws(TestFailure) in
    let fonts = Fonts(families: ["No Family Of This Name", "Monaco"], size: 14)
    try expect(fonts.names, is: ["Monaco"])
  },
  Test("A file name in decomposed form") { () throws(TestFailure) in
    let decomposed = try picked(Row(letters: [("\u{1112}\u{1161}\u{11AB}", 2)]))
    try expect(decomposed.pixels == (try picked(Row("한"))).pixels, "both are drawn alike")
  },
  Test("A pair that a font would join") { () throws(TestFailure) in
    let joining = "Helvetica Neue"
    let font = Fonts(families: [joining], size: 14).face(for: "f", plain).font
    try expect(font.familyName, is: joining)
    try expect(glyphs(of: "fi", in: font), is: 1)
    for fonts in [Fontset(families: [joining]), Fontset()] {
      let together = try picked(Row("fi->"), fonts)
      let width = fonts.cell.width
      for (place, letter) in "fi->".enumerated() {
        let alone = try picked(
          Row(
            letters: "fi->".enumerated().map { ($0.offset == place ? String(letter) : " ", 1) }),
          fonts)
        let cell = place * width..<(place + 1) * width
        try expect(alone.columnsWithInk().contains { cell.contains($0) }, "\(letter) is drawn")
        try expect(
          areAlike(together, alone, in: cell), "\(letter) is drawn in its cell as it is alone")
      }
    }
  },
]

private func areAlike(_ one: Picked, _ other: Picked, in columns: Range<Int>) -> Bool {
  columns.allSatisfy { x in
    (0..<one.height).allSatisfy { one.at(x, $0) == other.at(x, $0) }
  }
}

private func glyphs(of text: String, in font: NSFont) -> Int {
  CTLineGetGlyphCount(
    CTLineCreateWithAttributedString(
      NSAttributedString(string: text, attributes: [.font: font])))
}

@MainActor
let testsOfStyles = [
  Test("Each style by itself") { () throws(TestFailure) in
    let faces = [plain, bold, italic, boldItalic]
    var pictures: [[Pixel]] = []
    for face in faces {
      pictures.append(try picked(Row("a").with { $0.style = face }).pixels)
    }
    for kind in underlines + [.struckOut, .over] {
      pictures.append(try underlined(kind, white, Row("a")).pixels)
    }
    try expect(Set(pictures).count, is: pictures.count)
  },
  Test("The look of each style") { () throws(TestFailure) in
    let fonts = Fonts(families: ["Menlo"], size: 14)
    let manager = NSFontManager.shared
    let boldFace = fonts.face(for: "a", bold)
    try expect(manager.traits(of: boldFace.font).contains(.boldFontMask), "a bold face")
    let italicFace = fonts.face(for: "a", italic)
    try expect(
      italicFace.isSlanted || manager.traits(of: italicFace.font).contains(.italicFontMask),
      "an italic face or slanted letters")
    try expect(fonts.face(for: "한", italic).isSlanted, "Hangul has no italic face")
  },
  Test("The look of the five underlines, of a line through and of a line above") {
    () throws(TestFailure) in
    let cell = Fontset().cell
    let lines = CellLines(cell: cell)
    let counts = [LineKind.straight, .double, .dotted, .dashed].map {
      lines.boxes(of: $0, over: 4 * cell.width).count
    }
    try expect(counts[0] == 1 && counts[1] == 2, "one line and two lines")
    try expect(counts[2] > counts[3] && counts[3] > 2, "a row of dots and a row of dashes")
    let wave = lines.wave(over: cell.width).map(\.y)
    try expect(Set(wave.map { ($0 * 10).rounded() }).count > 2, "a wave")
    let through = try present(lines.boxes(of: .struckOut, over: 1).first, "a line through")
    try expect(through.rows.upperBound < cell.baseline, "through the letters")
    let over = try present(lines.boxes(of: .over, over: 1).first, "a line above")
    try expect(over.rows.lowerBound, is: 0)
  },
  Test("Two styles in one cell") { () throws(TestFailure) in
    let one = try picked(Row("a").with { $0.style = bold })
    let two = try picked(Row("a").with { $0.style = boldItalic })
    try expect(one.pixels != two.pixels, "bold and italic beside bold")
    let cell = Fontset().cell
    var both = Sheet(cell.points(cell.width), cell.points(cell.height))
    both.cells(Row("a"))
    both.line(.struckOut, cells: 1, color: white)
    let struckOut = try picked(both)
    both.line(.straight, cells: 1, color: white)
    try expect(struckOut.pixels != (try picked(both)).pixels, "underlined beside struck out")
  },
  Test("Each underline in a colour") { () throws(TestFailure) in
    let wanted = Pixel(red: 255, green: 0, blue: 0, alpha: 255)
    for kind in underlines {
      let picture = try underlined(kind, red, Row("aaaa"))
      try expect(picture.pixels.contains(wanted), "\(kind) is red")
      try expect(
        picture.pixels.contains { $0.green > 200 && $0.blue > 200 }, "the text stays white")
    }
  },
  Test("The font has no bold face") { () throws(TestFailure) in
    let fonts = Fontset(families: ["Monaco"])
    try expect(
      Fonts(families: ["Monaco"], size: 14).face(for: "a", bold).isThickened, "thicker strokes")
    let letter = Row("a").with { $0.color = red }
    let thin = try picked(letter, fonts)
    let thick = try picked(letter.with { $0.style = bold }, fonts)
    try expect(thick.light() > thin.light(), "the strokes are thicker")
    try expect(
      thick.pixels.allSatisfy { $0.green == 0 && $0.blue == 0 }, "the strokes are red")
  },
  Test("A bold label whose letters have no bold face, one, or both") { () throws(TestFailure) in
    let thin = try label("a", plain)
    let thick = try label("a", bold)
    try expect(thick.light() > thin.light(), "the strokes of a are thicker")
    let syllable = try label("한", bold)
    let both = try label("한a", bold)
    let end = try present(syllable.columnsWithInk().last, "the syllable")
    try expect(
      areAlike(both, syllable, in: 0..<end + 1), "the syllable is drawn in its bold face alone")
  },
  Test("A direct colour") { () throws(TestFailure) in
    var sheet = Sheet(4, 4)
    sheet.fill(CGRect(x: 0, y: 0, width: 4, height: 4), navy)
    let wanted = Pixel(red: 18, green: 52, blue: 86, alpha: 255)
    try expect(Set(try picked(sheet).pixels), is: [wanted])
  },
  Test("A direct colour of a text and of an underline") { () throws(TestFailure) in
    let wanted = Pixel(red: 18, green: 52, blue: 86, alpha: 255)
    let large = Fontset(size: 72)
    let text = try picked(Row("I").with { $0.color = navy }, large)
    try expect(text.pixels.contains(wanted), "a stroke of the text")
    let underline = try underlined(.straight, navy, Row(" "))
    try expect(underline.pixels.contains(wanted), "the underline")
  },
  Test("A window that lets the desktop through") { () throws(TestFailure) in
    var sheet = Sheet(8, 4)
    sheet.base = 0x0000_00C7
    sheet.fill(CGRect(x: 4, y: 0, width: 4, height: 4), navy)
    let picture = try picked(sheet)
    try expect(picture.at(1, 1).alpha, is: 0xC7)
    try expect(picture.at(12, 1).alpha, is: 0xFF)
  },
]

@MainActor
let testsOfThePicture = [
  Test("The cursor on a syllable") { () throws(TestFailure) in
    let cell = Fontset().cell
    var sheet = Sheet(cell.points(3 * cell.width), cell.points(cell.height))
    sheet.cursor(.block, cells: 2)
    let empty = try picked(sheet)
    try expect(empty.columnsWithInk(), is: Array(0..<2 * cell.width))
    sheet.cells(Row("한").with { $0.color = black })
    try expect(empty.pixels != (try picked(sheet)).pixels, "the syllable can be read in it")
  },
  Test("The other shapes on a syllable") { () throws(TestFailure) in
    let cell = Fontset().cell
    let whole = Array(0..<2 * cell.width)
    for shape in [CursorShape.underline, .outline, .bar] {
      var sheet = Sheet(cell.points(3 * cell.width), cell.points(cell.height))
      sheet.cursor(shape, cells: 2)
      let picture = try picked(sheet)
      let ink = picture.columnsWithInk()
      try expect(
        shape == .bar ? ink.first == 0 && ink.count < cell.width / 2 : ink == whole,
        "\(shape) has its width")
      try expect(
        picture.at(cell.width, cell.height / 2) == picture.background,
        "\(shape) leaves the syllable free")
    }
  },
  Test("The window moves to a screen of scale 1") { () throws(TestFailure) in
    try expectTheScale(from: 2, to: 1)
  },
  Test("The window moves to a screen of scale 2") { () throws(TestFailure) in
    try expectTheScale(from: 1, to: 2)
  },
  Test("Every Hangul syllable passes over the screen") { () throws(TestFailure) in
    var kept = Kept<Int, Int>(mostBytes: 300)
    for number in 0..<11_172 {
      let value = kept.value(for: number) { Weighed(value: number * 2, bytes: 3) }
      try expect(value, is: number * 2)
      try expect(kept.count <= 100, "no more are kept than the limit")
    }
  },
  Test("The same text is drawn again") { () throws(TestFailure) in
    var kept = Kept<String, Int>(mostBytes: 2)
    let first = ["a", "b"].map { letter in
      kept.value(for: letter) { Weighed(value: 1, bytes: 1) }
    }
    let again = ["b", "a"].map { letter in
      kept.value(for: letter) { Weighed(value: 2, bytes: 1) }
    }
    try expect(first + again, is: [1, 1, 1, 1])
  },
  Test("The oldest texts are given up first, as many as a new one needs") {
    () throws(TestFailure) in
    var kept = Kept<String, Int>(mostBytes: 4)
    let texts = [("a", 1), ("b", 1), ("c", 2), ("a", 1), ("d", 2), ("c", 2), ("b", 1)]
    let made = texts.enumerated().map { place, text in
      kept.value(for: text.0) { Weighed(value: place, bytes: text.1) }
    }
    try expect(made, is: [0, 1, 2, 0, 4, 2, 6])
  },
  Test("A text that takes more than all kept ones may") { () throws(TestFailure) in
    var kept = Kept<String, Int>(mostBytes: 2)
    let made = ["a", "long", "a", "long"].enumerated().map { place, letter in
      kept.value(for: letter) { Weighed(value: place, bytes: letter.count) }
    }
    try expect(made, is: [0, 1, 0, 3])
  },
  Test("More than there is room for") { () throws(TestFailure) in
    var sheet = Sheet(30, 4)
    sheet.item(9) { $0.put(box: CGRect(x: 0, y: 0, width: 20, height: 4)) }
    sheet.fill(CGRect(x: 10, y: 0, width: 20, height: 4), white)
    sheet.item(10) { _ in }
    try expect(try picked(sheet).columnsWithInk(), is: Array(20..<40))
  },
  Test("A long name") { () throws(TestFailure) in
    let name = "로그인 화면을 고치는 일"
    let endsAfterASyllable = (1..<name.count).map { String(name.prefix($0)) }.filter {
      !$0.hasSuffix(" ")
    }
    for terminalFont in [true, false] {
      for (width, shown) in [(CGFloat(60), "로그인"), (80, "로그인 화면")] {
        var fitting: [String] = []
        for beginning in endsAfterASyllable {
          let widest = try labelled(beginning + "…", 300, terminalFont).columnsWithInk().last
          if try present(widest, "the text \(beginning)") < Int(width) * 2 {
            fitting.append(beginning)
          }
        }
        try expect(fitting.last, is: shown)
        let cut = try labelled(name, width, terminalFont)
        try expect(
          cut.pixels == (try labelled(shown + "…", 300, terminalFont)).pixels,
          "\(shown) is shown with the mark in \(width) points")
      }
    }
  },
  Test("Centred words that fit") { () throws(TestFailure) in
    let centred = try onAButton("닫기", .center).columnsWithInk()
    let first = try present(centred.first, "the words")
    let last = try present(centred.last, "the words")
    let start = Int(placeOfAButton.minX) * 2
    let middle = Int(placeOfAButton.midX) * 2
    try expect(
      abs(first + last + 1 - 2 * middle) <= 4, "\(first) to \(last) stand around \(middle)")
    let atTheLeft = try present(
      try onAButton("닫기", .start).columnsWithInk().first, "the words at the left")
    try expect((start..<start + 6).contains(atTheLeft), "\(atTheLeft) is at the left edge")
  },
  Test("Words that fit at the right") { () throws(TestFailure) in
    let ink = try onAButton("⌘T", .end).columnsWithInk()
    let first = try present(ink.first, "the words")
    let last = try present(ink.last, "the words")
    let start = Int(placeOfAButton.minX) * 2
    let end = Int(placeOfAButton.maxX) * 2
    try expect((end - 2..<end).contains(last), "\(last) is at the right edge")
    try expect(first > start + 6, "\(first) leaves room before the words")
  },
  Test("Words that do not fit") { () throws(TestFailure) in
    for words in ["다시 시작하기", "Ctrl+Shift+T"] {
      let atTheLeft = try onAButton(words, .start)
      for align in [TextAlign.center, .end] {
        try expect(
          atTheLeft.pixels == (try onAButton(words, align)).pixels, "both are drawn alike")
      }
      let place = Int(placeOfAButton.minX) * 2..<Int(placeOfAButton.maxX) * 2
      let ink = atTheLeft.columnsWithInk()
      try expect(!ink.isEmpty && ink.allSatisfy { place.contains($0) }, "no letter is outside")
    }
  },
  Test("The words of a field") { () throws(TestFailure) in
    let picture = try field("결제", "")
    let first = try present(picture.columnsWithInk().first, "the words")
    try expect(first < 6, "\(first) is at the left edge")
  },
  Test("A sign that turns") { () throws(TestFailure) in
    var pictures: [[Pixel]] = []
    for step in UInt8(0)..<8 {
      var sheet = Sheet(12, 12)
      sheet.item(7) { item in
        item.put(box: CGRect(x: 0, y: 0, width: 12, height: 12))
        item.put(step)
        item.put(color: red)
      }
      pictures.append(try picked(sheet).pixels)
    }
    try expect(Set(pictures).count, is: 8)
  },
  Test("A name that is longer than the field") { () throws(TestFailure) in
    let short = try field("", "")
    let long = try field(String(repeating: "이름", count: 20), "")
    let cursors = [short, long].map { picture in
      (0..<picture.width).filter {
        picture.at($0, 2) == Pixel(red: 255, green: 0, blue: 0, alpha: 255)
      }
    }
    try expect(cursors[0].first, is: 0)
    try expect(cursors[1].last, is: long.width - 1)
    let other = try field(String(repeating: "이름", count: 19) + "이글", "")
    let cursor = try present(cursors[1].first, "the cursor")
    let differing = (0..<long.width).filter { x in
      (0..<long.height).contains { long.at(x, $0) != other.at(x, $0) }
    }
    let roomOfASyllable = 2 * Fontset().cell.width
    try expect(!differing.isEmpty, "the last letter is shown")
    try expect(
      differing.allSatisfy { (cursor - roomOfASyllable..<cursor).contains($0) },
      "it stands right before the cursor")
  },
  Test("The end of the selection that shift moves") { () throws(TestFailure) in
    for isBefore in [false, true] {
      let picture = try field(["", "ab", "", ""], isBefore)
      let cursor = Pixel(red: 255, green: 0, blue: 0, alpha: 255)
      let columns = (0..<picture.width).filter { picture.at($0, 2) == cursor }
      try expect(columns.first == 0, is: isBefore)
    }
  },
  Test("A thin letter behind the cursor of a field") { () throws(TestFailure) in
    for before in ["", "i", "a "] {
      let parts = [before, "l", "", ""]
      let covered = try field(parts, true)
      let uncovered = try field(parts, false)
      let cursor = Pixel(red: 255, green: 0, blue: 0, alpha: 255)
      let columns = (0..<covered.width).filter { covered.at($0, 2) == cursor }
      let last = try present(columns.last, "the cursor")
      let hasAStroke = { (x: Int) in
        (0..<uncovered.height).contains { uncovered.at(x, $0).green > 128 }
      }
      try expect(!columns.contains(where: hasAStroke), "no stroke is under the cursor")
      try expect((last + 1..<last + 5).contains(where: hasAStroke), "the letter is beside it")
    }
  },
  Test("A syllable grows in the field") { () throws(TestFailure) in
    let pictures = [try field("결", "ㅈ"), try field("결", "제"), try field("결제", "")]
    try expect(Set(pictures.map(\.pixels)).count, is: 3)
  },
]

@MainActor
private func expectTheScale(from first: CGFloat, to second: CGFloat) throws(TestFailure) {
  var painter = Painter(scale: first)
  let bitmap = try blank(NSSize(width: 40, height: 40))
  let context = try present(NSGraphicsContext(bitmapImageRep: bitmap)?.cgContext, "a context")
  var sheet = Sheet(40, 40)
  sheet.cells(Row("ab"))
  guard case .picture(let picture) = try order(1, sheet.write) else {
    throw .missing("a picture")
  }
  withExtendedLifetime(bitmap) {
    painter.draw(
      picture, on: Surface(context: context, size: sheet.size, scale: first))
  }
  try expect(painter.keptTexts, is: 2)
  painter.use(scale: second)
  try expect(painter.keptTexts, is: 0)
  try expect(painter.cell.scale, is: second)
}

@MainActor
private func labelled(_ text: String, _ width: CGFloat, _ terminalFont: Bool) throws(TestFailure)
  -> Picked
{
  var sheet = Sheet(300, 20)
  sheet.label(
    text, in: CGRect(x: 0, y: 0, width: width, height: 20), terminalFont: terminalFont)
  return try picked(sheet)
}

@MainActor
private func onAButton(_ text: String, _ align: TextAlign) throws(TestFailure) -> Picked {
  var sheet = Sheet(80, 20)
  sheet.item(5) { item in
    item.put(box: placeOfAButton)
    item.put(look: (false, false, 12))
    item.put(align.rawValue)
    item.put(color: white)
    item.put(text)
  }
  return try picked(sheet)
}

@MainActor
private func field(_ before: String, _ composition: String) throws(TestFailure) -> Picked {
  try field([before, "", composition, ""], false)
}

@MainActor
private func field(_ parts: [String], _ hasTheCursorBeforeTheSelection: Bool)
  throws(TestFailure) -> Picked
{
  var sheet = Sheet(60, 20)
  sheet.item(6) { item in
    item.put(box: CGRect(x: 0, y: 0, width: 60, height: 20))
    item.put(look: (false, false, 14))
    item.put(color: white)
    item.put(color: red)
    item.put(color: navy)
    item.put(hasTheCursorBeforeTheSelection)
    for text in parts {
      item.put(text)
    }
  }
  return try picked(sheet)
}
