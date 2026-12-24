import Foundation

enum Weight {
  case none
  case light
  case heavy
  case double

  init(digit: UInt16) {
    switch digit & 0xF {
    case 1: self = .light
    case 2: self = .heavy
    case 3: self = .double
    default: self = .none
    }
  }
}

struct Arms {
  let up: Weight
  let right: Weight
  let down: Weight
  let left: Weight

  init(digits: UInt16) {
    up = Weight(digit: digits >> 12)
    right = Weight(digit: digits >> 8)
    down = Weight(digit: digits >> 4)
    left = Weight(digit: digits)
  }
}

struct Dashes {
  let count: Int
  let isHeavy: Bool
  let isUpright: Bool
}

enum Corner {
  case downAndRight
  case downAndLeft
  case upAndLeft
  case upAndRight
}

struct Eighths {
  let columns: Range<Int>
  let rows: Range<Int>
}

enum Shape {
  case arms(Arms)
  case dashes(Dashes)
  case corner(Corner)
  case diagonals(rising: Bool, falling: Bool)
  case blocks([Eighths])
  case shade(CGFloat)
}

private let armsFrom250C: [UInt16] = [
  0x0110, 0x0210, 0x0120, 0x0220, 0x0011, 0x0012, 0x0021, 0x0022,
  0x1100, 0x1200, 0x2100, 0x2200, 0x1001, 0x1002, 0x2001, 0x2002,
  0x1110, 0x1210, 0x2110, 0x1120, 0x2120, 0x2210, 0x1220, 0x2220,
  0x1011, 0x1012, 0x2011, 0x1021, 0x2021, 0x2012, 0x1022, 0x2022,
  0x0111, 0x0112, 0x0211, 0x0212, 0x0121, 0x0122, 0x0221, 0x0222,
  0x1101, 0x1102, 0x1201, 0x1202, 0x2101, 0x2102, 0x2201, 0x2202,
  0x1111, 0x1112, 0x1211, 0x1212, 0x2111, 0x1121, 0x2121, 0x2112,
  0x2211, 0x1122, 0x1221, 0x2212, 0x1222, 0x2122, 0x2221, 0x2222,
]

private let armsFrom2550: [UInt16] = [
  0x0303, 0x3030, 0x0310, 0x0130, 0x0330, 0x0013, 0x0031, 0x0033,
  0x1300, 0x3100, 0x3300, 0x1003, 0x3001, 0x3003, 0x1310, 0x3130,
  0x3330, 0x1013, 0x3031, 0x3033, 0x0313, 0x0131, 0x0333, 0x1303,
  0x3101, 0x3303, 0x1313, 0x3131, 0x3333,
]

private let armsFrom2574: [UInt16] = [
  0x0001, 0x1000, 0x0100, 0x0010, 0x0002, 0x2000,
  0x0200, 0x0020, 0x0201, 0x1020, 0x0102, 0x2010,
]

private let upperLeft = Eighths(columns: 0..<4, rows: 0..<4)
private let upperRight = Eighths(columns: 4..<8, rows: 0..<4)
private let lowerLeft = Eighths(columns: 0..<4, rows: 4..<8)
private let lowerRight = Eighths(columns: 4..<8, rows: 4..<8)

private let quadrantsFrom2596: [[Eighths]] = [
  [lowerLeft],
  [lowerRight],
  [upperLeft],
  [upperLeft, lowerLeft, lowerRight],
  [upperLeft, lowerRight],
  [upperLeft, upperRight, lowerLeft],
  [upperLeft, upperRight, lowerRight],
  [upperRight],
  [upperRight, lowerLeft],
  [upperRight, lowerLeft, lowerRight],
]

extension Shape {
  init?(of text: String) {
    let scalars = text.unicodeScalars
    guard let scalar = scalars.first, scalars.count == 1 else {
      return nil
    }
    let code = Int(scalar.value)
    guard (0x2500...0x259F).contains(code) else {
      return nil
    }
    self = code < 0x2580 ? Shape.line(code) : Shape.block(code)
  }

  private static func line(_ code: Int) -> Shape {
    switch code {
    case 0x2500: .arms(Arms(digits: 0x0101))
    case 0x2501: .arms(Arms(digits: 0x0202))
    case 0x2502: .arms(Arms(digits: 0x1010))
    case 0x2503: .arms(Arms(digits: 0x2020))
    case 0x2504...0x2507: dashes(code - 0x2504, count: 3)
    case 0x2508...0x250B: dashes(code - 0x2508, count: 4)
    case 0x250C...0x254B: .arms(Arms(digits: armsFrom250C[code - 0x250C]))
    case 0x254C...0x254F: dashes(code - 0x254C, count: 2)
    case 0x2550...0x256C: .arms(Arms(digits: armsFrom2550[code - 0x2550]))
    case 0x256D: .corner(.downAndRight)
    case 0x256E: .corner(.downAndLeft)
    case 0x256F: .corner(.upAndLeft)
    case 0x2570: .corner(.upAndRight)
    case 0x2571: .diagonals(rising: true, falling: false)
    case 0x2572: .diagonals(rising: false, falling: true)
    case 0x2573: .diagonals(rising: true, falling: true)
    default: .arms(Arms(digits: armsFrom2574[code - 0x2574]))
    }
  }

  private static func dashes(_ place: Int, count: Int) -> Shape {
    .dashes(Dashes(count: count, isHeavy: place % 2 == 1, isUpright: place >= 2))
  }

  private static func block(_ code: Int) -> Shape {
    switch code {
    case 0x2580: .blocks([Eighths(columns: 0..<8, rows: 0..<4)])
    case 0x2581...0x2588: .blocks([Eighths(columns: 0..<8, rows: (0x2588 - code)..<8)])
    case 0x2589...0x258F: .blocks([Eighths(columns: 0..<(0x2590 - code), rows: 0..<8)])
    case 0x2590: .blocks([Eighths(columns: 4..<8, rows: 0..<8)])
    case 0x2591...0x2593: .shade(CGFloat(code - 0x2590) / 4)
    case 0x2594: .blocks([Eighths(columns: 0..<8, rows: 0..<1)])
    case 0x2595: .blocks([Eighths(columns: 7..<8, rows: 0..<8)])
    default: .blocks(quadrantsFrom2596[code - 0x2596])
    }
  }
}

struct PixelBox: Equatable {
  let columns: Range<Int>
  let rows: Range<Int>
}

struct Strokes {
  let light: Range<Int>
  let heavy: Range<Int>
  let double: Range<Int>

  init(across length: Int, thickness: Int) {
    let start = max(0, (length - thickness) / 2)
    let heavyStart = max(0, (length - 2 * thickness) / 2)
    light = start..<max(start + 1, min(length, start + thickness))
    heavy = heavyStart..<max(heavyStart + 1, min(length, heavyStart + 2 * thickness))
    double = max(0, light.lowerBound - thickness)..<min(length, light.upperBound + thickness)
  }
}

struct Arm {
  let weight: Weight
  let opposite: Weight
  let sides: [Weight]
  let isFromTheStart: Bool

  func end(across strokes: Strokes) -> Int {
    if sides.contains(.heavy) {
      return far(strokes.heavy)
    }
    let sidesDiffer = sides.first != sides.last
    if sidesDiffer || weight == opposite {
      return far(sides.contains(.double) ? strokes.double : strokes.light)
    }
    return sides.contains(.none) ? far(strokes.light) : near(strokes.light)
  }

  func near(_ stroke: Range<Int>) -> Int {
    isFromTheStart ? stroke.lowerBound : stroke.upperBound
  }

  private func far(_ stroke: Range<Int>) -> Int {
    isFromTheStart ? stroke.upperBound : stroke.lowerBound
  }

  func reach(to end: Int, in length: Int) -> Range<Int> {
    isFromTheStart ? 0..<max(0, end) : min(end, length)..<length
  }
}

struct CellShapes {
  let width: Int
  let height: Int
  let thickness: Int

  init(width: Int, height: Int) {
    self.width = width
    self.height = height
    thickness = max(1, Int((Double(height) / 16).rounded()))
  }

  private var upright: Strokes { Strokes(across: width, thickness: thickness) }
  private var level: Strokes { Strokes(across: height, thickness: thickness) }

  var middle: (column: Range<Int>, row: Range<Int>) { (upright.light, level.light) }

  func boxes(of arms: Arms) -> [PixelBox] {
    let up = Arm(
      weight: arms.up, opposite: arms.down, sides: [arms.left, arms.right], isFromTheStart: true)
    let down = Arm(
      weight: arms.down, opposite: arms.up, sides: [arms.left, arms.right], isFromTheStart: false)
    let left = Arm(
      weight: arms.left, opposite: arms.right, sides: [arms.up, arms.down], isFromTheStart: true)
    let right = Arm(
      weight: arms.right, opposite: arms.left, sides: [arms.up, arms.down], isFromTheStart: false)
    let standing = [up, down].flatMap { pieces(of: $0, along: upright, across: level) }
    let lying = [left, right].flatMap { pieces(of: $0, along: level, across: upright) }
    return standing.map { piece in
      PixelBox(columns: piece.lane, rows: piece.arm.reach(to: piece.end, in: height))
    }
      + lying.map { piece in
        PixelBox(columns: piece.arm.reach(to: piece.end, in: width), rows: piece.lane)
      }
  }

  private struct Piece {
    let arm: Arm
    let lane: Range<Int>
    let end: Int
  }

  private func pieces(of arm: Arm, along lanes: Strokes, across: Strokes) -> [Piece] {
    let end = arm.end(across: across)
    switch arm.weight {
    case .none:
      return []
    case .light:
      return [Piece(arm: arm, lane: lanes.light, end: end)]
    case .heavy:
      return [Piece(arm: arm, lane: lanes.heavy, end: end)]
    case .double:
      let firstLane = lanes.double.lowerBound..<lanes.light.lowerBound
      let lastLane = lanes.light.upperBound..<lanes.double.upperBound
      let inner = arm.near(across.light)
      return [
        Piece(arm: arm, lane: firstLane, end: arm.sides.first == .double ? inner : end),
        Piece(arm: arm, lane: lastLane, end: arm.sides.last == .double ? inner : end),
      ]
    }
  }

  func boxes(of dashes: Dashes) -> [PixelBox] {
    let strokes = dashes.isUpright ? upright : level
    let lane = dashes.isHeavy ? strokes.heavy : strokes.light
    return solids(count: dashes.count, in: dashes.isUpright ? height : width).map { solid in
      dashes.isUpright
        ? PixelBox(columns: lane, rows: solid) : PixelBox(columns: solid, rows: lane)
    }
  }

  private func solids(count: Int, in length: Int) -> [Range<Int>] {
    let step = Double(length) / Double(count)
    var solids: [Range<Int>] = []
    var start = 0
    for place in 0..<count {
      let gapStart = max(start + 1, Int(((Double(place) + 0.3) * step).rounded()))
      let gapEnd = max(gapStart + 1, Int(((Double(place) + 0.7) * step).rounded()))
      if gapEnd < length {
        solids.append(start..<gapStart)
        start = gapEnd
      }
    }
    return solids + [start..<length]
  }

  func boxes(of blocks: [Eighths]) -> [PixelBox] {
    blocks.map { block in
      PixelBox(columns: pixels(block.columns, of: width), rows: pixels(block.rows, of: height))
    }
  }

  private func pixels(_ eighths: Range<Int>, of length: Int) -> Range<Int> {
    let start = Int((Double(eighths.lowerBound * length) / 8).rounded())
    let end = Int((Double(eighths.upperBound * length) / 8).rounded())
    return end > start
      ? start..<end : (start < length ? start..<start + 1 : length - 1..<length)
  }
}
