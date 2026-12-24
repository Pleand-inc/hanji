import Foundation

enum RequestFailure: Error {
  case unread(any Error)
  case empty
  case unknownKind(UInt8)
  case endsInsideAField
  case wrongNumberOfFields(Int)
  case unknownKindOfKey
  case reasonIsNoText
}

enum KindOfRequest: UInt8 {
  case makeAKey = 1
  case givePublicKey = 2
  case sign = 3
  case signAfterAsking = 4
  case tellWhetherThereIsAnEnclave = 5
}

enum KindOfKey: UInt8 {
  case signsAlone = 1
  case asksForAPerson = 2
}

enum Request {
  case makeAKey(KindOfKey)
  case givePublicKey(of: Data)
  case sign(Data, with: Data)
  case signAfterAsking(Data, with: Data, reason: String)
  case tellWhetherThereIsAnEnclave
}

struct FieldAndRest {
  let field: Data
  let rest: Data
}

let bytesOfALength = 4

func number(from bytes: Data) -> Int {
  bytes.reduce(0) { $0 << 8 | Int($1) }
}

func firstField(of bytes: Data) throws(RequestFailure) -> FieldAndRest {
  let head = bytes.prefix(bytesOfALength)
  guard head.count == bytesOfALength else {
    throw .endsInsideAField
  }
  let length = number(from: head)
  let body = bytes.dropFirst(bytesOfALength)
  let field = body.prefix(length)
  guard field.count == length else {
    throw .endsInsideAField
  }
  return FieldAndRest(field: Data(field), rest: Data(body.dropFirst(length)))
}

func fields(in bytes: Data) throws(RequestFailure) -> [Data] {
  var found: [Data] = []
  var rest = bytes
  while !rest.isEmpty {
    let next = try firstField(of: rest)
    found.append(next.field)
    rest = next.rest
  }
  return found
}

func fields(_ count: Int, in bytes: Data) throws(RequestFailure) -> [Data] {
  let found = try fields(in: bytes)
  guard found.count == count else {
    throw .wrongNumberOfFields(found.count)
  }
  return found
}

func kindOfKey(in field: Data) throws(RequestFailure) -> KindOfKey {
  guard field.count == 1, let byte = field.first, let kind = KindOfKey(rawValue: byte) else {
    throw .unknownKindOfKey
  }
  return kind
}

func reason(in field: Data) throws(RequestFailure) -> String {
  guard let text = String(data: field, encoding: .utf8), !text.isEmpty else {
    throw .reasonIsNoText
  }
  return text
}

func request(in bytes: Data) throws(RequestFailure) -> Request {
  guard let first = bytes.first else {
    throw .empty
  }
  guard let kind = KindOfRequest(rawValue: first) else {
    throw .unknownKind(first)
  }
  let rest = Data(bytes.dropFirst())
  switch kind {
  case .makeAKey:
    let given = try fields(1, in: rest)
    return .makeAKey(try kindOfKey(in: given[0]))
  case .givePublicKey:
    let given = try fields(1, in: rest)
    return .givePublicKey(of: given[0])
  case .sign:
    let given = try fields(2, in: rest)
    return .sign(given[1], with: given[0])
  case .signAfterAsking:
    let given = try fields(3, in: rest)
    return .signAfterAsking(given[2], with: given[0], reason: try reason(in: given[1]))
  case .tellWhetherThereIsAnEnclave:
    guard rest.isEmpty else {
      throw .wrongNumberOfFields(try fields(in: rest).count)
    }
    return .tellWhetherThereIsAnEnclave
  }
}

func bytesOfTheRequest(from input: FileHandle) throws(RequestFailure) -> Data {
  let read: Data?
  do {
    read = try input.readToEnd()
  } catch {
    throw .unread(error)
  }
  guard let bytes = read else {
    throw .empty
  }
  return bytes
}
