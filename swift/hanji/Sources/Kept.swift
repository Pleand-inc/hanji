struct Weighed<Value> {
  let value: Value
  let bytes: Int
}

struct Kept<Key: Hashable, Value> {
  private let mostBytes: Int
  private var values: [Key: Weighed<Value>] = [:]
  private var keys: [Int: Key] = [:]
  private var numberOfTheNext = 0
  private var bytes = 0

  init(mostBytes: Int) {
    self.mostBytes = mostBytes
  }

  var count: Int { values.count }

  mutating func value(for key: Key, make: () -> Weighed<Value>) -> Value {
    if let kept = values[key] {
      return kept.value
    }
    let made = make()
    guard made.bytes <= mostBytes else {
      return made.value
    }
    while bytes + made.bytes > mostBytes {
      giveUpTheOldest()
    }
    values[key] = made
    keys[numberOfTheNext] = key
    numberOfTheNext += 1
    bytes += made.bytes
    return made.value
  }

  private mutating func giveUpTheOldest() {
    let oldest = numberOfTheNext - keys.count
    if let key = keys.removeValue(forKey: oldest), let given = values.removeValue(forKey: key) {
      bytes -= given.bytes
    }
  }
}
