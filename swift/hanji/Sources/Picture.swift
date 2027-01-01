import AppKit

struct Color: Hashable {
  let red: UInt8
  let green: UInt8
  let blue: UInt8
  let alpha: UInt8

  init(from reader: inout Reader) throws(Malformed) {
    red = try reader.number(UInt8.self)
    green = try reader.number(UInt8.self)
    blue = try reader.number(UInt8.self)
    alpha = try reader.number(UInt8.self)
  }

  var drawn: CGColor {
    CGColor(
      srgbRed: CGFloat(red) / 255, green: CGFloat(green) / 255, blue: CGFloat(blue) / 255,
      alpha: CGFloat(alpha) / 255)
  }
}

extension CGPoint {
  init(from reader: inout Reader) throws(Malformed) {
    self.init(x: try reader.length(), y: try reader.length())
  }
}

extension CGSize {
  init(from reader: inout Reader) throws(Malformed) {
    self.init(width: try reader.length(), height: try reader.length())
  }
}

extension CGRect {
  init(from reader: inout Reader) throws(Malformed) {
    self.init(origin: try CGPoint(from: &reader), size: try CGSize(from: &reader))
  }
}

struct Style: Hashable {
  let bold: Bool
  let italic: Bool
}

struct Cluster: Equatable {
  let column: Int
  let cells: Int
  let text: String

  init(from reader: inout Reader) throws(Malformed) {
    column = Int(try reader.number(UInt16.self))
    cells = Int(try reader.number(UInt8.self))
    text = try reader.text(of: Int(try reader.number(UInt16.self)))
  }

  static func several(from reader: inout Reader) throws(Malformed) -> [Cluster] {
    let count = try reader.number(UInt16.self)
    var clusters: [Cluster] = []
    clusters.reserveCapacity(Int(count))
    for _ in 0..<count {
      clusters.append(try Cluster(from: &reader))
    }
    return clusters
  }
}

struct Fill {
  let box: CGRect
  let radius: CGFloat
  let color: Color

  init(from reader: inout Reader) throws(Malformed) {
    box = try CGRect(from: &reader)
    radius = try reader.length()
    color = try Color(from: &reader)
  }
}

struct Outline {
  let shape: Fill
  let thickness: CGFloat

  init(from reader: inout Reader) throws(Malformed) {
    shape = try Fill(from: &reader)
    thickness = try reader.length()
  }
}

struct Cells {
  let place: CGPoint
  let style: Style
  let color: Color
  let clusters: [Cluster]

  init(from reader: inout Reader) throws(Malformed) {
    place = try CGPoint(from: &reader)
    style = Style(bold: try reader.flag(), italic: try reader.flag())
    color = try Color(from: &reader)
    clusters = try Cluster.several(from: &reader)
  }
}

enum LineKind: UInt8 {
  case straight = 1
  case double
  case curly
  case dotted
  case dashed
  case struckOut
  case over
}

struct Line {
  let place: CGPoint
  let cells: Int
  let kind: LineKind
  let color: Color

  init(from reader: inout Reader) throws(Malformed) {
    place = try CGPoint(from: &reader)
    cells = Int(try reader.number(UInt16.self))
    let value = try reader.number(UInt8.self)
    guard let kind = LineKind(rawValue: value) else {
      throw .value(value)
    }
    self.kind = kind
    color = try Color(from: &reader)
  }
}

struct LabelLook: Hashable {
  let inTheTerminalFont: Bool
  let bold: Bool
  let size: CGFloat

  init(from reader: inout Reader) throws(Malformed) {
    inTheTerminalFont = try reader.flag()
    bold = try reader.flag()
    size = try reader.length()
  }
}

enum TextAlign: UInt8 {
  case start = 1
  case center
  case end
}

struct Label {
  let box: CGRect
  let look: LabelLook
  let align: TextAlign
  let color: Color
  let text: String

  init(from reader: inout Reader) throws(Malformed) {
    box = try CGRect(from: &reader)
    look = try LabelLook(from: &reader)
    let value = try reader.number(UInt8.self)
    guard let align = TextAlign(rawValue: value) else {
      throw .value(value)
    }
    self.align = align
    color = try Color(from: &reader)
    text = try reader.text()
  }
}

struct Field {
  let box: CGRect
  let look: LabelLook
  let color: Color
  let cursorColor: Color
  let selectionColor: Color
  let hasTheCursorBeforeTheSelection: Bool
  let before: String
  let selected: String
  let composition: String
  let after: String

  init(from reader: inout Reader) throws(Malformed) {
    box = try CGRect(from: &reader)
    look = try LabelLook(from: &reader)
    color = try Color(from: &reader)
    cursorColor = try Color(from: &reader)
    selectionColor = try Color(from: &reader)
    hasTheCursorBeforeTheSelection = try reader.flag()
    before = try reader.text()
    selected = try reader.text()
    composition = try reader.text()
    after = try reader.text()
  }
}

struct Sign {
  let box: CGRect
  let step: UInt8
  let color: Color

  init(from reader: inout Reader) throws(Malformed) {
    box = try CGRect(from: &reader)
    step = try reader.number(UInt8.self)
    color = try Color(from: &reader)
  }
}

enum CursorShape: UInt8 {
  case block = 1
  case bar
  case underline
  case outline
}

struct Cursor {
  let place: CGPoint
  let cells: Int
  let shape: CursorShape
  let color: Color

  init(from reader: inout Reader) throws(Malformed) {
    place = try CGPoint(from: &reader)
    cells = Int(try reader.number(UInt8.self))
    let value = try reader.number(UInt8.self)
    guard let shape = CursorShape(rawValue: value) else {
      throw .value(value)
    }
    self.shape = shape
    color = try Color(from: &reader)
  }
}

enum Item {
  case fill(Fill)
  case outline(Outline)
  case cells(Cells)
  case line(Line)
  case label(Label)
  case field(Field)
  case sign(Sign)
  case cursor(Cursor)
  case clip(CGRect)
  case endOfTheClip
  case inputPlace(CGRect)

  init(from reader: inout Reader) throws(Malformed) {
    let kind = try reader.number(UInt8.self)
    switch kind {
    case 1: self = .fill(try Fill(from: &reader))
    case 2: self = .outline(try Outline(from: &reader))
    case 3: self = .cells(try Cells(from: &reader))
    case 4: self = .line(try Line(from: &reader))
    case 5: self = .label(try Label(from: &reader))
    case 6: self = .field(try Field(from: &reader))
    case 7: self = .sign(try Sign(from: &reader))
    case 8: self = .cursor(try Cursor(from: &reader))
    case 9: self = .clip(try CGRect(from: &reader))
    case 10: self = .endOfTheClip
    case 11: self = .inputPlace(try CGRect(from: &reader))
    default: throw .kind(kind)
    }
  }

  var opensClips: Int {
    switch self {
    case .clip: 1
    case .endOfTheClip: -1
    case .fill, .outline, .cells, .line, .label, .field, .sign, .cursor, .inputPlace: 0
    }
  }
}

struct Picture {
  let number: UInt32
  let size: CGSize
  let base: Color
  let items: [Item]

  init(from reader: inout Reader) throws(Malformed) {
    number = try reader.number(UInt32.self)
    size = try CGSize(from: &reader)
    base = try Color(from: &reader)
    var items: [Item] = []
    var openClips = 0
    for _ in 0..<(try reader.number(UInt32.self)) {
      let item = try Item(from: &reader)
      openClips += item.opensClips
      guard openClips >= 0 else {
        throw .clips
      }
      items.append(item)
    }
    guard openClips == 0 else {
      throw .clips
    }
    self.items = items
  }
}
