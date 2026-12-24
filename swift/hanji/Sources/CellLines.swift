import Foundation

private let pointsOfAWave = 8

struct CellLines {
  let cell: CellSize
  let thickness: Int

  init(cell: CellSize) {
    self.cell = cell
    thickness = max(1, Int((Double(cell.height) / 16).rounded()))
  }

  func boxes(of kind: LineKind, over width: Int) -> [PixelBox] {
    let whole = 0..<width
    switch kind {
    case .straight:
      return [PixelBox(columns: whole, rows: rows(below: thickness))]
    case .double:
      let rows = rows(below: 3 * thickness)
      return [
        PixelBox(columns: whole, rows: rows.prefix(thickness)),
        PixelBox(columns: whole, rows: rows.suffix(thickness)),
      ]
    case .dotted:
      return pieces(of: thickness, over: width)
    case .dashed:
      return pieces(of: 3 * thickness, over: width)
    case .struckOut:
      let middle = cell.baseline - Int((Double(cell.baseline) * 0.3).rounded())
      return [PixelBox(columns: whole, rows: middle..<middle + thickness)]
    case .over:
      return [PixelBox(columns: whole, rows: 0..<thickness)]
    case .curly:
      return []
    }
  }

  func wave(over width: Int) -> [CGPoint] {
    let rows = rows(below: 3 * thickness)
    let middle = Double(rows.lowerBound + rows.upperBound) / 2
    let swing = Double(thickness)
    let length = Double(cell.width)
    return stride(from: 0, through: width * pointsOfAWave, by: cell.width).map { step in
      let x = Double(step) / Double(pointsOfAWave)
      return CGPoint(x: x, y: middle - swing * sin(2 * .pi * x / length))
    }
  }

  private func rows(below needed: Int) -> Range<Int> {
    let wanted = cell.baseline + thickness + 1
    let start = max(0, min(wanted, cell.height - needed))
    return start..<max(start + 1, min(cell.height, start + needed))
  }

  private func pieces(of length: Int, over width: Int) -> [PixelBox] {
    let rows = rows(below: thickness)
    return stride(from: 0, to: width, by: length + thickness).map { start in
      PixelBox(columns: start..<min(width, start + length), rows: rows)
    }
  }
}
