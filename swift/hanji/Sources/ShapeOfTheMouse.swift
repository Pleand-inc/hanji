import AppKit

enum ShapeOfTheMouse: UInt8 {
  case arrow = 1
  case hand
  case text

  init(from reader: inout Reader) throws(Malformed) {
    let value = try reader.number(UInt8.self)
    guard let shape = ShapeOfTheMouse(rawValue: value) else {
      throw .value(value)
    }
    self = shape
  }

  var cursor: NSCursor {
    switch self {
    case .arrow: .arrow
    case .hand: .pointingHand
    case .text: .iBeam
    }
  }
}
