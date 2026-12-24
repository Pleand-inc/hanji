import AppKit

private let sizesOfText = 6...72
private let levelLine = 0x2500
private let uprightLine = 0x2502
private let upperHalf = 0x2580
private let lowerHalf = 0x2584
private let fullBlock = 0x2588
private let frameAndBlock = [levelLine, uprightLine, 0x250C, 0x2510, 0x2514, 0x2518, fullBlock]
private let allLines = 0x2500...0x257F
private let allBlocks = 0x2580...0x259F
private let cornersAndDiagonals = 7
private let shades = 3

private enum Side: CaseIterable {
  case left
  case right
  case top
  case bottom

  var opposite: Side {
    switch self {
    case .left: .right
    case .right: .left
    case .top: .bottom
    case .bottom: .top
    }
  }
}

private let sidesOfAWord: [String: Set<Side>] = [
  "LEFT": [.left], "RIGHT": [.right], "HORIZONTAL": [.left, .right],
  "UP": [.top], "UPPER": [.top], "DOWN": [.bottom], "LOWER": [.bottom],
  "VERTICAL": [.top, .bottom],
]

private func sidesReached(by code: Int) throws(TestFailure) -> Set<Side> {
  let name = try present(Unicode.Scalar(code)?.properties.name, "the name of \(code)")
  let words = name.split(separator: " ").map(String.init)
  let named = Set(words.flatMap { sidesOfAWord[$0] ?? [] })
  return words.contains("BLOCK")
    ? Set(Side.allCases).subtracting(named.map(\.opposite)) : named
}

private struct Edges {
  let left: Set<Int>
  let right: Set<Int>
  let top: Set<Int>
  let bottom: Set<Int>

  init(_ boxes: [PixelBox], _ shapes: CellShapes) {
    left = Set(boxes.filter { $0.columns.contains(0) }.flatMap(\.rows))
    right = Set(boxes.filter { $0.columns.contains(shapes.width - 1) }.flatMap(\.rows))
    top = Set(boxes.filter { $0.rows.contains(0) }.flatMap(\.columns))
    bottom = Set(boxes.filter { $0.rows.contains(shapes.height - 1) }.flatMap(\.columns))
  }

  func pixels(at side: Side) -> Set<Int> {
    switch side {
    case .left: left
    case .right: right
    case .top: top
    case .bottom: bottom
    }
  }
}

private struct ShapesInACell {
  let shapes: CellShapes

  @MainActor
  init(size: Int, scale: CGFloat) {
    let cell = Fontset(size: CGFloat(size), scale: scale).cell
    shapes = CellShapes(width: cell.width, height: cell.height)
  }

  func boxes(of code: Int) -> [PixelBox]? {
    guard let scalar = Unicode.Scalar(code), let shape = Shape(of: String(scalar)) else {
      return nil
    }
    return switch shape {
    case .arms(let arms): shapes.boxes(of: arms)
    case .dashes(let dashes): shapes.boxes(of: dashes)
    case .blocks(let blocks): shapes.boxes(of: blocks)
    case .corner, .diagonals, .shade: nil
    }
  }

  func edges(of code: Int) throws(TestFailure) -> Edges {
    Edges(try present(boxes(of: code), "the shape of \(code)"), shapes)
  }
}

private func touch(_ one: Set<Int>, _ other: Set<Int>) -> Bool {
  one.contains { other.contains($0) || other.contains($0 - 1) || other.contains($0 + 1) }
}

private func reaches(_ edge: Set<Int>, _ line: Set<Int>) -> Bool {
  !line.isEmpty && edge.isSuperset(of: line)
}

@MainActor
private func picked(above: String, below: String) throws(TestFailure) -> Picked {
  let cell = Fontset().cell
  var sheet = Sheet(cell.points(cell.width), cell.points(2 * cell.height))
  sheet.cells(Row(above))
  sheet.cells(Row(below).with { $0.place.y = cell.points(cell.height) })
  return try picked(sheet)
}

@MainActor
let testsOfShapes = [
  Test("A frame around a text") { () throws(TestFailure) in
    for size in sizesOfText {
      for scale in [CGFloat(1), 2] {
        let cell = ShapesInACell(size: size, scale: scale)
        let level = try cell.edges(of: levelLine)
        let upright = try cell.edges(of: uprightLine)
        for code in frameAndBlock {
          let edges = try cell.edges(of: code)
          for side in try sidesReached(by: code) {
            let line = side == .left || side == .right ? level : upright
            try expect(
              reaches(edges.pixels(at: side), line.pixels(at: side.opposite)),
              "\(code) at \(size) meets what stands at its \(side)")
          }
        }
        let full = try cell.edges(of: fullBlock)
        for side in Side.allCases {
          let length = side == .left || side == .right ? cell.shapes.height : cell.shapes.width
          try expect(full.pixels(at: side).count, is: length)
        }
      }
    }
  },
  Test("The other lines and blocks") { () throws(TestFailure) in
    let cell = ShapesInACell(size: 14, scale: 2)
    let codes = allLines.filter { cell.boxes(of: $0) != nil }
    try expect(codes.count, is: allLines.count - cornersAndDiagonals)
    for code in codes {
      let edges = try cell.edges(of: code)
      for side in try sidesReached(by: code) {
        for other in codes where try sidesReached(by: other).contains(side.opposite) {
          let neighbour = try cell.edges(of: other).pixels(at: side.opposite)
          try expect(
            touch(edges.pixels(at: side), neighbour), "\(other) at the \(side) of \(code)")
        }
      }
    }
    let blocks = allBlocks.filter { cell.boxes(of: $0) != nil }
    try expect(blocks.count, is: allBlocks.count - shades)
    let full = try cell.edges(of: fullBlock)
    for code in blocks {
      let edges = try cell.edges(of: code)
      for side in try sidesReached(by: code) {
        try expect(
          touch(edges.pixels(at: side), full.pixels(at: side.opposite)),
          "a full block at the \(side) of \(code)")
      }
    }
    for code in codes + blocks {
      let edges = try cell.edges(of: code)
      let reached = Set(Side.allCases.filter { !edges.pixels(at: $0).isEmpty })
      try expect(reached, is: try sidesReached(by: code))
    }
    try expect(
      cell.boxes(of: upperHalf)?.first?.rows.upperBound,
      is: cell.boxes(of: lowerHalf)?.first?.rows.lowerBound)
  },
  Test("The other lines and blocks: round corners and diagonals") { () throws(TestFailure) in
    let cell = Fontset().cell
    for text in ["─╮", "╭─", "─╯", "╰─"] {
      let picture = try picked(Row(text))
      let touches = (0..<cell.height).contains { y in
        picture.at(cell.width - 1, y) != picture.background
          && picture.at(cell.width, y) != picture.background
      }
      try expect(touches, "the two of \(text) touch")
    }
    for (above, below) in [("╭", "│"), ("╮", "│"), ("│", "╯"), ("│", "╰"), ("╭", "╰")] {
      let picture = try picked(above: above, below: below)
      let touches = (0..<cell.width).contains { x in
        picture.at(x, cell.height - 1) != picture.background
          && picture.at(x, cell.height) != picture.background
      }
      try expect(touches, "\(above) and the \(below) below it touch")
    }
    for (text, rises, falls) in [("╱", true, false), ("╲", false, true), ("╳", true, true)] {
      let picture = try picked(Row(text))
      try expect(picture.columnsWithInk().count, is: picture.width)
      try expect(picture.rowsWithInk().count, is: picture.height)
      let (right, bottom) = (picture.width - 1, picture.height - 1)
      for (x, y) in (rises ? [(0, bottom), (right, 0)] : [])
        + (falls ? [(0, 0), (right, bottom)] : [])
      {
        try expect(picture.at(x, y) != picture.background, "\(text) reaches its corner")
      }
    }
  },
  Test("The other lines and blocks: each has its own form") { () throws(TestFailure) in
    let cell = ShapesInACell(size: 14, scale: 2)
    let forms = allLines.compactMap { cell.boxes(of: $0) }.map { boxes in
      Set(boxes.flatMap { box in box.rows.flatMap { y in box.columns.map { [$0, y] } } })
    }
    try expect(Set(forms).count, is: forms.count)
  },
  Test("The shades") { () throws(TestFailure) in
    var lights: [Int] = []
    for text in ["░", "▒", "▓", "█"] {
      lights.append(try picked(Row(text)).light())
    }
    try expect(lights == lights.sorted() && Set(lights).count == 4, "each covers more")
  },
]
