import Foundation

enum Malformed: Error, Equatable {
  case endsEarly
  case goesOn(Int)
  case length(Int)
  case kind(UInt8)
  case value(UInt8)
  case clips
}

struct Reader {
  private let bytes: [UInt8]
  private var next = 0

  init(_ bytes: [UInt8]) {
    self.bytes = bytes
  }

  mutating func number<Number: FixedWidthInteger>(_ type: Number.Type) throws(Malformed) -> Number {
    let count = Number.bitWidth / 8
    guard next + count <= bytes.count else {
      throw .endsEarly
    }
    var number = Number.zero
    for place in 0..<count {
      number |= Number(truncatingIfNeeded: bytes[next + place]) << (place * 8)
    }
    next += count
    return number
  }

  mutating func length() throws(Malformed) -> CGFloat {
    CGFloat(Float(bitPattern: try number(UInt32.self)))
  }

  mutating func flag() throws(Malformed) -> Bool {
    let value = try number(UInt8.self)
    guard value < 2 else {
      throw .value(value)
    }
    return value == 1
  }

  mutating func text() throws(Malformed) -> String {
    try text(of: Int(try number(UInt32.self)))
  }

  mutating func text(of count: Int) throws(Malformed) -> String {
    guard next + count <= bytes.count else {
      throw .endsEarly
    }
    let text = String(decoding: bytes[next..<next + count], as: UTF8.self)
    next += count
    return text
  }

  func end() throws(Malformed) {
    guard next == bytes.count else {
      throw .goesOn(bytes.count - next)
    }
  }
}

struct Writer {
  private(set) var bytes: [UInt8] = []

  mutating func put<Number: FixedWidthInteger>(_ number: Number) {
    for place in 0..<Number.bitWidth / 8 {
      bytes.append(UInt8(truncatingIfNeeded: number >> (place * 8)))
    }
  }

  mutating func put(_ flag: Bool) {
    put(UInt8(flag ? 1 : 0))
  }

  mutating func put(_ length: CGFloat) {
    put(Float(length).bitPattern)
  }

  mutating func put(_ text: String) {
    let letters = Array(text.utf8)
    put(UInt32(truncatingIfNeeded: letters.count))
    bytes += letters
  }
}

let longestMessage = 16_777_216

struct Message {
  let kind: UInt8
  let body: [UInt8]

  var bytes: Data {
    var head = Writer()
    head.put(UInt32(truncatingIfNeeded: body.count + 1))
    head.put(kind)
    return Data(head.bytes + body)
  }
}

struct Incoming {
  private var bytes: [UInt8] = []

  mutating func add(_ data: Data) {
    bytes += data
  }

  mutating func next() throws(Malformed) -> Message? {
    guard bytes.count >= 4 else {
      return nil
    }
    var head = Reader(Array(bytes[..<4]))
    let length = Int(try head.number(UInt32.self))
    guard (1...longestMessage).contains(length) else {
      throw .length(length)
    }
    guard bytes.count >= 4 + length else {
      return nil
    }
    let message = Message(kind: bytes[4], body: Array(bytes[5..<4 + length]))
    bytes.removeFirst(4 + length)
    return message
  }

  func end() throws(Malformed) {
    guard bytes.isEmpty else {
      throw .endsEarly
    }
  }
}
