import Foundation

struct TextPlace: Equatable {
  let row: Int
  let column: Int

  init(row: Int, column: Int) {
    self.row = row
    self.column = column
  }

  init(from reader: inout Reader) throws(Malformed) {
    row = Int(try reader.number(UInt16.self))
    column = Int(try reader.number(UInt16.self))
  }
}

struct TerminalFacts {
  let cell: CGSize
  let isFocused: Bool
  let start: TextPlace
  let end: TextPlace
  let rows: [[Cluster]]

  init(from reader: inout Reader) throws(Malformed) {
    cell = try CGSize(from: &reader)
    isFocused = try reader.flag()
    start = try TextPlace(from: &reader)
    end = try TextPlace(from: &reader)
    var rows: [[Cluster]] = []
    for _ in 0..<(try reader.number(UInt16.self)) {
      rows.append(try Cluster.several(from: &reader))
    }
    self.rows = rows
  }
}

struct Letter: Equatable {
  let place: TextPlace
  let cells: Int
  let range: NSRange
}

struct ShownText {
  let text: String
  let lines: [NSRange]
  private let letters: [Letter]

  init(_ rows: [[Cluster]]) {
    var text = ""
    var lines: [NSRange] = []
    var letters: [Letter] = []
    var end = 0
    func add(_ shown: String, at place: TextPlace, over cells: Int) {
      let count = shown.utf16.count
      letters.append(
        Letter(place: place, cells: cells, range: NSRange(location: end, length: count)))
      text += shown
      end += count
    }
    for (row, clusters) in rows.enumerated() {
      let start = end
      var column = 0
      for cluster in clusters {
        while column < cluster.column {
          add(" ", at: TextPlace(row: row, column: column), over: 1)
          column += 1
        }
        add(cluster.text, at: TextPlace(row: row, column: column), over: cluster.cells)
        column += cluster.cells
      }
      if row < rows.count - 1 {
        add("\n", at: TextPlace(row: row, column: column), over: 0)
      }
      lines.append(NSRange(location: start, length: end - start))
    }
    self.text = text
    self.lines = lines
    self.letters = letters
  }

  var length: Int { text.utf16.count }

  func line(of offset: Int) -> Int {
    lines.lastIndex { $0.location <= offset } ?? 0
  }

  func part(_ range: NSRange) -> String {
    let start = min(max(0, range.location), length)
    let end = min(max(start, range.location + range.length), length)
    return (text as NSString).substring(with: NSRange(location: start, length: end - start))
  }

  func offset(of place: TextPlace) -> Int {
    guard lines.indices.contains(place.row) else {
      return length
    }
    let letter = letters.first {
      $0.place.row == place.row && $0.place.column + max(1, $0.cells) > place.column
    }
    let line = lines[place.row]
    return letter?.range.location ?? line.location + line.length
  }

  func range(from start: TextPlace, to end: TextPlace) -> NSRange {
    let first = offset(of: start)
    return NSRange(location: first, length: max(0, offset(of: end) - first))
  }

  func range(at place: TextPlace) -> NSRange {
    let letter = letters.first {
      $0.place.row == place.row && $0.place.column <= place.column
        && $0.place.column + $0.cells > place.column
    }
    return letter?.range ?? NSRange(location: offset(of: place), length: 0)
  }

  func cells(of range: NSRange) -> CGRect {
    let boxes = letters.filter { letter in
      range.length == 0
        ? NSLocationInRange(range.location, letter.range)
        : NSIntersectionRange(letter.range, range).length > 0
    }.map { letter in
      CGRect(x: letter.place.column, y: letter.place.row, width: letter.cells, height: 1)
    }
    return boxes.dropFirst().reduce(boxes.first ?? .null) { $0.union($1) }
  }
}
