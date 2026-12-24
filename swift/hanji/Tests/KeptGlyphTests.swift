import AppKit

private let mostBytesOfKeptGlyphs = 20_000_000
private let leastBytesOfBitmapsOfMacOS = 8_000_000
private let mostDifferenceOfAChannel = 2
private let bytesOfAPixel = 4
private let composedSyllables = 0xAC00...0xD7A3
private let pictographs = 0x1F300...0x1F6FF
private let plain = Style(bold: false, italic: false)
private let bold = Style(bold: true, italic: false)
private let italic = Style(bold: false, italic: true)

private struct CellOfTwo {
  let row: Int
  let place: Int
}

private struct DrawnCells {
  let bytes: [UInt8]
  let bytesOfARow: Int
  let bytesOfAPixel: Int
  let cell: CellSize

  func pixels(in wide: CellOfTwo) -> [UInt8] {
    let width = 2 * cell.width * bytesOfAPixel
    return (wide.row * cell.height..<(wide.row + 1) * cell.height).flatMap { y in
      let start = y * bytesOfARow + wide.place * width
      return bytes[start..<start + width]
    }
  }

  func hasInk(in wide: CellOfTwo) -> Bool {
    let pixels = pixels(in: wide)
    return pixels.indices.contains { pixels[$0] != pixels[$0 % bytesOfAPixel] }
  }
}

@MainActor
private struct ScreenOfCells {
  private var painter: Painter
  private let bitmap: NSBitmapImageRep
  private let surface: Surface

  init(columns: Int, rows: Int, _ fonts: Fontset) throws(TestFailure) {
    painter = Painter(scale: fonts.scale)
    painter.use(FontSettings(number: 1, families: fonts.families, size: fonts.size))
    let cell = painter.cell
    bitmap = try blank(NSSize(width: columns * cell.width, height: rows * cell.height))
    let context = try present(NSGraphicsContext(bitmapImageRep: bitmap)?.cgContext, "a context")
    context.scaleBy(x: fonts.scale, y: fonts.scale)
    surface = Surface(
      context: context,
      size: CGSize(
        width: cell.points(columns * cell.width), height: cell.points(rows * cell.height)),
      scale: fonts.scale)
  }

  var cell: CellSize { painter.cell }
  var keptTexts: Int { painter.keptTexts }

  mutating func show(_ rows: [Row]) throws(TestFailure) {
    var sheet = Sheet(surface.size.width, surface.size.height)
    for (number, row) in rows.enumerated() {
      let top = cell.points(number * cell.height)
      sheet.cells(row.with { $0.place.y = top })
    }
    try show(sheet)
  }

  mutating func show(labels: [String]) throws(TestFailure) {
    var sheet = Sheet(surface.size.width, surface.size.height)
    for label in labels {
      sheet.label(label, in: CGRect(origin: .zero, size: surface.size), terminalFont: true)
    }
    try show(sheet)
  }

  private mutating func show(_ sheet: Sheet) throws(TestFailure) {
    guard case .picture(let picture) = try order(1, sheet.write) else {
      throw .missing("a picture")
    }
    painter.draw(picture, on: surface)
    surface.context.flush()
  }

  mutating func bytesFreedByForgetting() -> Int {
    let before = bytesInUse()
    painter.forgetTexts()
    return before - bytesInUse()
  }

  func drawn() throws(TestFailure) -> DrawnCells {
    let image = try present(surface.context.makeImage(), "an image")
    return DrawnCells(
      bytes: Array(try present(image.dataProvider?.data as Data?, "the pixels of the image")),
      bytesOfARow: image.bytesPerRow, bytesOfAPixel: image.bitsPerPixel / 8, cell: cell)
  }
}

private func bytesInUse() -> Int {
  Int(mstats().bytes_used)
}

private func parts<Value>(of values: [Value], each count: Int) -> [[Value]] {
  stride(from: 0, to: values.count, by: count).map { start in
    Array(values[start..<min(values.count, start + count)])
  }
}

private func texts(of codes: ClosedRange<Int>, where fits: (Unicode.Scalar) -> Bool) -> [String] {
  codes.compactMap { Unicode.Scalar($0) }.filter(fits).map { String(Character($0)) }
}

private func wideRows(_ texts: [String], each count: Int, _ style: Style) -> [Row] {
  parts(of: texts, each: count).map { part in
    Row(letters: part.map { ($0, 2) }).with { $0.style = style }
  }
}

private func places(in rows: [Row]) -> [CellOfTwo] {
  rows.enumerated().flatMap { number, row in
    row.letters.indices.map { CellOfTwo(row: number, place: $0) }
  }
}

private func areAlike(_ one: [UInt8], _ other: [UInt8]) -> Bool {
  one.count == other.count
    && zip(one, other).allSatisfy { abs(Int($0) - Int($1)) <= mostDifferenceOfAChannel }
}

@MainActor
let testsOfKeptGlyphs = [
  Test("Every Hangul syllable passes over the screen: hanji keeps at most 20 MB, macOS the bitmaps")
  {
    () throws(TestFailure) in
    let syllables = texts(of: composedSyllables) { _ in true }
    try expect(syllables.count, is: 11_172)
    let (inARow, rows) = (40, 28)
    var screen = try ScreenOfCells(columns: 2 * inARow, rows: rows, Fontset())
    try screen.show([Row("a")])
    let before = bytesInUse()
    for style in [bold, italic, plain] {
      for frame in parts(of: syllables, each: inARow * rows) {
        try autoreleasepool { () throws(TestFailure) in
          let shown = wideRows(frame, each: inARow, style)
          try screen.show(shown)
          let drawn = try screen.drawn()
          for place in places(in: shown) {
            try expect(
              drawn.hasInk(in: place),
              "\(shown[place.row].letters[place.place].text) is shown in \(style)")
          }
        }
      }
    }
    let kept = screen.bytesFreedByForgetting()
    try expect(kept > 0 && kept <= mostBytesOfKeptGlyphs, "\(kept) bytes are kept")
    let left = bytesInUse() - before
    try expect(left >= leastBytesOfBitmapsOfMacOS, "\(left) bytes of bitmaps are left")
  },
  Test("Syllables with two marks pass over the screen: hanji keeps at most 20 MB of them") {
    () throws(TestFailure) in
    let (inARow, rows) = (40, 28)
    let marked = texts(of: composedSyllables) { _ in true }.map { "\($0)\u{301}\u{323}" }
    var screen = try ScreenOfCells(columns: 2 * inARow, rows: rows, Fontset())
    for frame in parts(of: Array(marked.prefix(6 * inARow * rows)), each: inARow * rows) {
      try autoreleasepool { () throws(TestFailure) in
        try screen.show(wideRows(frame, each: inARow, plain))
      }
    }
    let kept = screen.bytesFreedByForgetting()
    try expect(kept > 0 && kept <= mostBytesOfKeptGlyphs, "\(kept) bytes are kept")
  },
  Test("Syllables with 1,000 marks pass over the screen: hanji keeps at most 20 MB of them") {
    () throws(TestFailure) in
    let marks = String(repeating: "\u{301}", count: 1000)
    let marked = texts(of: composedSyllables) { _ in true }.prefix(1000).map { $0 + marks }
    var screen = try ScreenOfCells(columns: 80, rows: 25, Fontset())
    try autoreleasepool { () throws(TestFailure) in
      try screen.show(wideRows(marked, each: 40, plain))
    }
    let kept = screen.bytesFreedByForgetting()
    try expect(kept > 0 && kept <= mostBytesOfKeptGlyphs, "\(kept) bytes are kept")
  },
  Test("Long labels pass over the screen: hanji keeps at most 20 MB of them") {
    () throws(TestFailure) in
    let labels = (1...1000).map { "\($0)" + String(repeating: "a한", count: 160) }
    var screen = try ScreenOfCells(columns: 80, rows: 2, Fontset())
    try autoreleasepool { () throws(TestFailure) in
      try screen.show(labels: labels)
    }
    let kept = screen.bytesFreedByForgetting()
    try expect(kept > 0 && kept <= mostBytesOfKeptGlyphs, "\(kept) bytes are kept")
  },
  Test("The same text is drawn again: in other rows") { () throws(TestFailure) in
    var screen = try ScreenOfCells(columns: 20, rows: 3, Fontset())
    let rows = ["abc 한글", "ls -la", "fn main"].map { Row($0) }
    try screen.show(rows)
    let made = screen.keptTexts
    try expect(made, is: Set(rows.flatMap { $0.letters.map(\.text) }).count)
    try screen.show(rows.reversed())
    try expect(screen.keptTexts, is: made)
    try screen.show([Row("z")])
    try expect(screen.keptTexts, is: made + 1)
  },
  Test("One screen needs more than is kept") { () throws(TestFailure) in
    let fonts = Fontset(size: 72, scale: 2)
    let (inARow, rows) = (20, 12)
    let emoji = texts(of: pictographs) { scalar in
      scalar.properties.isEmojiPresentation && !scalar.properties.isEmojiModifier
    }
    let shown = wideRows(Array(emoji.prefix(inARow * rows)), each: inARow, plain).flatMap {
      [$0, Row("")]
    }
    try expect(places(in: shown).count, is: inARow * rows)
    var screen = try ScreenOfCells(columns: 2 * inARow, rows: 2 * rows, fonts)
    let bytesOfAGlyph = 2 * screen.cell.width * screen.cell.height * bytesOfAPixel
    try expect(
      inARow * rows * bytesOfAGlyph > mostBytesOfKeptGlyphs, "the glyphs take more than is kept")
    try screen.show(wideRows(["한"], each: 1, plain))
    let before = bytesInUse()
    try autoreleasepool { () throws(TestFailure) in
      try screen.show(shown)
    }
    let kept = bytesInUse() - before
    try expect(kept <= mostBytesOfKeptGlyphs, "\(kept) bytes are kept")
    let drawn = try screen.drawn()
    var alone = try ScreenOfCells(columns: 2, rows: 1, fonts)
    for place in places(in: shown) {
      let text = shown[place.row].letters[place.place].text
      try alone.show(wideRows([text], each: 1, plain))
      let whole = try alone.drawn()
      let only = CellOfTwo(row: 0, place: 0)
      try expect(whole.hasInk(in: only), "\(text) is drawn")
      try expect(
        areAlike(drawn.pixels(in: place), whole.pixels(in: only)), "\(text) is shown whole")
    }
  },
]
