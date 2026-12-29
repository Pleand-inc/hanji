import AppKit

let black: UInt32 = 0x0000_00FF
let white: UInt32 = 0xFFFF_FFFF
let red: UInt32 = 0xFF00_00FF
let navy: UInt32 = 0x1234_56FF

struct Row {
  var place = CGPoint.zero
  var style = Style(bold: false, italic: false)
  var color = white
  var letters: [(text: String, cells: Int)]

  init(_ text: String) {
    letters = text.map { (String($0), isWide($0) ? 2 : 1) }
  }

  init(letters: [(text: String, cells: Int)]) {
    self.letters = letters
  }

  func with(_ change: (inout Row) -> Void) -> Row {
    var row = self
    change(&row)
    return row
  }
}

private func isWide(_ letter: Character) -> Bool {
  letter.unicodeScalars.contains { scalar in
    (0x1100...0x11FF).contains(scalar.value) || (0xAC00...0xD7A3).contains(scalar.value)
      || scalar.value >= 0x1F000
  }
}

extension Writer {
  mutating func put(color: UInt32) {
    put(color.byteSwapped)
  }

  mutating func put(box: CGRect) {
    put(box.minX)
    put(box.minY)
    put(box.width)
    put(box.height)
  }

  mutating func put(clusters letters: [(text: String, cells: Int)]) {
    put(UInt16(letters.count))
    var column = 0
    for letter in letters {
      put(UInt16(column))
      put(UInt8(letter.cells))
      let bytes = Array(letter.text.utf8)
      put(UInt16(bytes.count))
      for byte in bytes {
        put(byte)
      }
      column += letter.cells
    }
  }

  mutating func put(look: (terminalFont: Bool, bold: Bool, size: CGFloat)) {
    put(look.terminalFont)
    put(look.bold)
    put(look.size)
  }
}

struct Sheet {
  let size: CGSize
  var base = black
  var number: UInt32 = 1
  private var items: [Writer] = []

  init(_ width: CGFloat, _ height: CGFloat) {
    size = CGSize(width: width, height: height)
  }

  mutating func item(_ kind: UInt8, _ write: (inout Writer) -> Void) {
    var writer = Writer()
    writer.put(kind)
    write(&writer)
    items.append(writer)
  }

  mutating func fill(_ box: CGRect, _ color: UInt32) {
    item(1) { item in
      item.put(box: box)
      item.put(CGFloat(0))
      item.put(color: color)
    }
  }

  mutating func cells(_ row: Row) {
    item(3) { item in
      item.put(row.place.x)
      item.put(row.place.y)
      item.put(row.style.bold)
      item.put(row.style.italic)
      item.put(color: row.color)
      item.put(clusters: row.letters)
    }
  }

  mutating func line(_ kind: LineKind, cells: UInt16, color: UInt32) {
    item(4) { item in
      item.put(CGFloat(0))
      item.put(CGFloat(0))
      item.put(cells)
      item.put(kind.rawValue)
      item.put(color: color)
    }
  }

  mutating func label(_ text: String, in box: CGRect, terminalFont: Bool) {
    item(5) { item in
      item.put(box: box)
      item.put(look: (terminalFont, false, 14))
      item.put(TextAlign.start.rawValue)
      item.put(color: white)
      item.put(text)
    }
  }

  mutating func cursor(_ shape: CursorShape, cells: UInt8) {
    item(8) { item in
      item.put(CGFloat(0))
      item.put(CGFloat(0))
      item.put(cells)
      item.put(shape.rawValue)
      item.put(color: red)
    }
  }

  func write(into writer: inout Writer) {
    writer.put(number)
    writer.put(size.width)
    writer.put(size.height)
    writer.put(color: base)
    writer.put(UInt32(items.count))
    for byte in items.flatMap(\.bytes) {
      writer.put(byte)
    }
  }
}

struct Fontset {
  var families = ["Menlo", "Apple SD Gothic Neo"]
  var size: CGFloat = 14
  var scale: CGFloat = 2

  var bytes: Data {
    message(2) { writer in
      writer.put(UInt32(1))
      writer.put(size)
      writer.put(UInt16(families.count))
      for family in families {
        writer.put(family)
      }
    }.bytes
  }

  @MainActor
  var cell: CellSize { Fonts(families: families, size: size).cell(at: scale) }
}

struct Pixel: Hashable {
  let red: UInt8
  let green: UInt8
  let blue: UInt8
  let alpha: UInt8
}

struct Picked {
  let width: Int
  let height: Int
  let pixels: [Pixel]

  init(_ image: Data) throws(TestFailure) {
    let image = try present(NSBitmapImageRep(data: image)?.cgImage, "an image")
    let data = try present(image.dataProvider?.data as Data?, "the pixels of the image")
    let bytes = Array(data)
    let step = image.bitsPerPixel / 8
    let line = image.bytesPerRow
    width = image.width
    height = image.height
    let columns = image.width
    pixels = (0..<image.height).flatMap { y in
      (0..<columns).map { x in
        let start = y * line + x * step
        return Pixel(
          red: bytes[start], green: bytes[start + 1], blue: bytes[start + 2],
          alpha: step == 4 ? bytes[start + 3] : .max)
      }
    }
  }

  func at(_ x: Int, _ y: Int) -> Pixel {
    pixels[y * width + x]
  }

  var background: Pixel { Pixel(red: 0, green: 0, blue: 0, alpha: 255) }

  func columnsWithInk() -> [Int] {
    (0..<width).filter { x in (0..<height).contains { at(x, $0) != background } }
  }

  func rowsWithInk() -> [Int] {
    (0..<height).filter { y in (0..<width).contains { at($0, y) != background } }
  }

  func light() -> Int {
    pixels.reduce(0) { $0 + Int($1.red) + Int($1.green) + Int($1.blue) }
  }
}

@MainActor
func blank(_ pixels: NSSize) throws(TestFailure) -> NSBitmapImageRep {
  do throws(DrawFailure) {
    return try emptyBitmap(of: pixels)
  } catch {
    throw .notDrawn(error)
  }
}

@MainActor
func picked(_ sheet: Sheet, _ fonts: Fontset = Fontset()) throws(TestFailure) -> Picked {
  let bytes = fonts.bytes + message(1, sheet.write).bytes
  let image: Data
  do throws(DrawFailure) {
    image = try drawn(bytes, at: fonts.scale).image
  } catch {
    throw .notDrawn(error)
  }
  return try Picked(image)
}

@MainActor
func picked(_ row: Row, _ fonts: Fontset = Fontset()) throws(TestFailure) -> Picked {
  let cell = fonts.cell
  let cells = row.letters.reduce(0) { $0 + $1.cells }
  var sheet = Sheet(cell.points(cells * cell.width), cell.points(cell.height))
  sheet.cells(row)
  return try picked(sheet, fonts)
}
