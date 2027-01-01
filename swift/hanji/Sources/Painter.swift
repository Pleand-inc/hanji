import AppKit

private let mostBytesOfCellTexts = 8_000_000
private let mostBytesOfLabels = 8_000_000
private let slant = CGAffineTransform(a: 1, b: 0, c: 0.21, d: 1, tx: 0, ty: 0)
private let pointsOfAThinCursor: CGFloat = 2
private let pointsOfTheCursorOfAField: CGFloat = 1
private let stepsOfATurn = 8.0

struct Surface {
  let context: CGContext
  let size: CGSize
  let scale: CGFloat

  func snapped(_ length: CGFloat) -> CGFloat {
    (length * scale).rounded() / scale
  }

  func snappedToTheLeft(_ length: CGFloat) -> CGFloat {
    (length * scale).rounded(.down) / scale
  }

  func placed(_ box: CGRect) -> CGRect {
    let left = snapped(box.minX)
    let right = snapped(box.maxX)
    let top = snapped(box.minY)
    let bottom = snapped(box.maxY)
    return CGRect(x: left, y: size.height - bottom, width: right - left, height: bottom - top)
  }

  func placed(_ pixels: PixelBox, in cell: CGPoint) -> CGRect {
    placed(
      CGRect(
        x: snapped(cell.x) + CGFloat(pixels.columns.lowerBound) / scale,
        y: snapped(cell.y) + CGFloat(pixels.rows.lowerBound) / scale,
        width: CGFloat(pixels.columns.count) / scale,
        height: CGFloat(pixels.rows.count) / scale))
  }
}

struct CellText: Hashable {
  let text: String
  let style: Style
  let cells: Int
}

struct LaidText {
  let line: InkedLine
  let fitting: Fitting
  let isSlanted: Bool
}

struct LabelText: Hashable {
  let text: String
  let look: LabelLook
  let width: CGFloat
}

struct LaidLabel {
  let line: InkedLine
  let spareWidth: CGFloat
}

@MainActor
struct Painter {
  private(set) var settings = FontSettings(number: 0, families: [], size: sizeWithoutASetting)
  private(set) var fonts = Fonts(families: [], size: sizeWithoutASetting)
  private(set) var cell: CellSize
  private(set) var inputPlace: CGRect?
  private var cellTexts = Kept<CellText, LaidText>(mostBytes: mostBytesOfCellTexts)
  private var labels = Kept<LabelText, LaidLabel?>(mostBytes: mostBytesOfLabels)

  init(scale: CGFloat) {
    cell = fonts.cell(at: scale)
  }

  var keptTexts: Int { cellTexts.count + labels.count }

  var metrics: Metrics {
    let interface = NSFont.systemFont(ofSize: settings.size)
    return Metrics(
      number: settings.number, families: fonts.names, cell: cell,
      interfaceLine: heightOfALine(of: interface) / settings.size,
      terminalLine: heightOfALine(of: fonts.first.font) / settings.size)
  }

  mutating func use(_ settings: FontSettings) {
    self.settings = settings
    fonts = Fonts(families: settings.families, size: settings.size)
    use(scale: cell.scale)
  }

  mutating func use(scale: CGFloat) {
    cell = fonts.cell(at: scale)
    forgetTexts()
  }

  mutating func forgetTexts() {
    cellTexts = Kept(mostBytes: mostBytesOfCellTexts)
    labels = Kept(mostBytes: mostBytesOfLabels)
  }

  mutating func draw(_ picture: Picture, on surface: Surface) {
    let context = surface.context
    inputPlace = nil
    context.saveGState()
    context.setShouldSmoothFonts(false)
    context.setAllowsFontSmoothing(false)
    context.setBlendMode(.copy)
    context.setFillColor(picture.base.drawn)
    context.fill(CGRect(origin: .zero, size: surface.size))
    context.setBlendMode(.normal)
    for item in picture.items {
      draw(item, on: surface)
    }
    context.restoreGState()
  }

  private mutating func draw(_ item: Item, on surface: Surface) {
    let context = surface.context
    switch item {
    case .fill(let fill): draw(fill, on: surface)
    case .outline(let outline): draw(outline, on: surface)
    case .cells(let cells): draw(cells, on: surface)
    case .line(let line): draw(line, on: surface)
    case .label(let label): draw(label, on: surface)
    case .field(let field): draw(field, on: surface)
    case .sign(let sign): draw(sign, on: surface)
    case .cursor(let cursor): draw(cursor, on: surface)
    case .clip(let box):
      context.saveGState()
      context.clip(to: surface.placed(box))
    case .endOfTheClip: context.restoreGState()
    case .inputPlace(let box): inputPlace = box
    }
  }

  private func rounded(_ box: CGRect, by radius: CGFloat) -> CGPath {
    let least = min(radius, box.width / 2, box.height / 2)
    let path = CGMutablePath()
    path.addRoundedRect(in: box, cornerWidth: least, cornerHeight: least)
    return path
  }

  private func draw(_ fill: Fill, on surface: Surface) {
    let context = surface.context
    let box = surface.placed(fill.box)
    context.setFillColor(fill.color.drawn)
    if fill.radius > 0 {
      context.addPath(rounded(box, by: fill.radius))
      context.fillPath()
    } else {
      context.fill(box)
    }
  }

  private func draw(_ outline: Outline, on surface: Surface) {
    let context = surface.context
    let thickness = max(1 / surface.scale, surface.snapped(outline.thickness))
    let box = surface.placed(outline.shape.box).insetBy(dx: thickness / 2, dy: thickness / 2)
    guard !box.isNull else {
      return
    }
    context.setStrokeColor(outline.shape.color.drawn)
    context.setLineWidth(thickness)
    if outline.shape.radius > 0 {
      context.addPath(rounded(box, by: max(0, outline.shape.radius - thickness / 2)))
      context.strokePath()
    } else {
      context.stroke(box)
    }
  }

  private mutating func draw(_ cells: Cells, on surface: Surface) {
    let context = surface.context
    let color = cells.color.drawn
    context.setFillColor(color)
    context.setStrokeColor(color)
    for cluster in cells.clusters {
      let place = CGPoint(
        x: surface.snapped(cells.place.x) + cell.points(cluster.column * cell.width),
        y: surface.snapped(cells.place.y))
      if let shape = Shape(of: cluster.text) {
        draw(shape, in: place, on: surface)
      } else {
        let text = CellText(text: cluster.text, style: cells.style, cells: cluster.cells)
        draw(laid(text), at: place, on: surface)
      }
    }
  }

  private mutating func laid(_ text: CellText) -> LaidText {
    let fonts = fonts
    let cell = cell
    return cellTexts.value(for: text) {
      Painter.laid(text, fonts: fonts, cell: cell)
    }
  }

  private static func laid(_ text: CellText, fonts: Fonts, cell: CellSize) -> Weighed<LaidText> {
    let letters = composed(text.text)
    let face = fonts.face(for: letters, text.style)
    let line = CTLineCreateWithAttributedString(attributed(letters, in: face))
    let laid = LaidText(
      line: InkedLine(line),
      fitting: cell.fitting(widthOf(line), cells: text.cells, size: face.font.pointSize),
      isSlanted: face.isSlanted)
    return Weighed(value: laid, bytes: mostBytes(of: line))
  }

  private func draw(_ text: LaidText, at place: CGPoint, on surface: Surface) {
    let context = surface.context
    let fitting = text.fitting
    let x = place.x + fitting.offset
    let y = surface.size.height - place.y - cell.points(cell.baseline) - fitting.lowering
    context.textMatrix = text.isSlanted ? slant : .identity
    guard fitting != .asItIs else {
      text.line.draw(at: CGPoint(x: x, y: y), on: context)
      return
    }
    context.saveGState()
    context.translateBy(x: x, y: y)
    context.scaleBy(x: fitting.scaling, y: fitting.scaling)
    text.line.draw(at: .zero, on: context)
    context.restoreGState()
  }

  private func draw(_ shape: Shape, in place: CGPoint, on surface: Surface) {
    let shapes = CellShapes(width: cell.width, height: cell.height)
    let context = surface.context
    let whole = PixelBox(columns: 0..<cell.width, rows: 0..<cell.height)
    switch shape {
    case .arms(let arms):
      context.fill(shapes.boxes(of: arms).map { surface.placed($0, in: place) })
    case .dashes(let dashes):
      context.fill(shapes.boxes(of: dashes).map { surface.placed($0, in: place) })
    case .blocks(let blocks):
      context.fill(shapes.boxes(of: blocks).map { surface.placed($0, in: place) })
    case .shade(let part):
      context.saveGState()
      context.setAlpha(part)
      context.fill(surface.placed(whole, in: place))
      context.restoreGState()
    case .corner(let corner):
      draw(
        CornerInCell(corner: corner, shapes: shapes, box: surface.placed(whole, in: place)),
        on: context)
    case .diagonals(let rising, let falling):
      let box = surface.placed(whole, in: place)
      context.saveGState()
      context.clip(to: box)
      context.setLineWidth(cell.points(shapes.thickness))
      if rising {
        strokeAcross(box, on: context, rising: true)
      }
      if falling {
        strokeAcross(box, on: context, rising: false)
      }
      context.restoreGState()
    }
  }

  private func strokeAcross(_ box: CGRect, on context: CGContext, rising: Bool) {
    let left = CGPoint(x: box.minX, y: rising ? box.minY : box.maxY)
    let right = CGPoint(x: box.maxX, y: rising ? box.maxY : box.minY)
    let beyond = CGSize(width: right.x - left.x, height: right.y - left.y)
    context.move(to: CGPoint(x: left.x - beyond.width, y: left.y - beyond.height))
    context.addLine(to: CGPoint(x: right.x + beyond.width, y: right.y + beyond.height))
    context.strokePath()
  }
}

extension Painter {
  private struct CornerInCell {
    let corner: Corner
    let shapes: CellShapes
    let box: CGRect
  }

  private func draw(_ corner: CornerInCell, on context: CGContext) {
    let box = corner.box
    let middle = corner.shapes.middle
    let x =
      box.minX
      + cell.points(middle.column.lowerBound + middle.column.upperBound) / 2
    let y = box.maxY - cell.points(middle.row.lowerBound + middle.row.upperBound) / 2
    let radius = min(box.width, box.height) / 2 - cell.points(corner.shapes.thickness) / 2
    let ends: (upright: CGFloat, level: CGFloat) =
      switch corner.corner {
      case .downAndRight: (box.minY, box.maxX)
      case .downAndLeft: (box.minY, box.minX)
      case .upAndLeft: (box.maxY, box.minX)
      case .upAndRight: (box.maxY, box.maxX)
      }
    context.setLineWidth(cell.points(corner.shapes.thickness))
    context.move(to: CGPoint(x: x, y: ends.upright))
    context.addArc(
      tangent1End: CGPoint(x: x, y: y), tangent2End: CGPoint(x: ends.level, y: y),
      radius: max(0, radius))
    context.addLine(to: CGPoint(x: ends.level, y: y))
    context.strokePath()
  }

  private func draw(_ line: Line, on surface: Surface) {
    let context = surface.context
    let lines = CellLines(cell: cell)
    let width = line.cells * cell.width
    let color = line.color.drawn
    context.setFillColor(color)
    switch line.kind {
    case .curly:
      context.setStrokeColor(color)
      context.setLineWidth(cell.points(lines.thickness))
      let wave = lines.wave(over: width).map { point in
        CGPoint(
          x: surface.snapped(line.place.x) + point.x / cell.scale,
          y: surface.size.height - surface.snapped(line.place.y) - point.y / cell.scale)
      }
      context.addLines(between: wave)
      context.strokePath()
    case .straight, .double, .dotted, .dashed, .struckOut, .over:
      let boxes = lines.boxes(of: line.kind, over: width)
      context.fill(boxes.map { surface.placed($0, in: line.place) })
    }
  }

  private mutating func draw(_ label: Label, on surface: Surface) {
    let text = LabelText(text: label.text, look: label.look, width: label.box.width)
    guard let drawn = laid(text) else {
      return
    }
    let roomBefore: CGFloat =
      switch label.align {
      case .start: 0
      case .center: drawn.spareWidth / 2
      case .end: drawn.spareWidth
      }
    let context = surface.context
    let color = label.color.drawn
    context.setFillColor(color)
    context.setStrokeColor(color)
    context.textMatrix = .identity
    let place = CGPoint(
      x: surface.snapped(label.box.minX + roomBefore),
      y: baseline(of: label.look, in: label.box, on: surface))
    drawn.line.draw(at: place, on: context)
  }

  private mutating func laid(_ label: LabelText) -> LaidLabel? {
    let fonts = fonts
    return labels.value(for: label) {
      let line = Painter.line(label.text, label.look, fonts: fonts)
      let bytes = mostBytes(of: line)
      let spareWidth = label.width - widthOf(line)
      if spareWidth >= 0 {
        let whole = LaidLabel(line: InkedLine(line), spareWidth: spareWidth)
        return Weighed(value: whole, bytes: bytes)
      }
      let ellipsis = Painter.line("…", label.look, fonts: fonts)
      let cut = CTLineCreateTruncatedLine(line, label.width, .end, ellipsis)
      return Weighed(
        value: cut.map { LaidLabel(line: InkedLine($0), spareWidth: 0) }, bytes: bytes)
    }
  }

  private static func line(_ text: String, _ look: LabelLook, fonts: Fonts) -> CTLine {
    guard look.inTheTerminalFont else {
      let face = Face(font: interfaceFont(look), isThickened: false, isSlanted: false)
      return CTLineCreateWithAttributedString(attributed(text, in: face))
    }
    let sized = fonts.sized(look.size)
    let letters = NSMutableAttributedString()
    for letter in text {
      let shown = composed(String(letter))
      let face = sized.face(for: shown, Style(bold: look.bold, italic: false))
      letters.append(attributed(shown, in: face))
    }
    return CTLineCreateWithAttributedString(letters)
  }

  private static func interfaceFont(_ look: LabelLook) -> NSFont {
    NSFont.systemFont(ofSize: look.size, weight: look.bold ? .bold : .regular)
  }

  private func baseline(of look: LabelLook, in box: CGRect, on surface: Surface) -> CGFloat {
    let font =
      look.inTheTerminalFont ? fonts.first.sized(look.size).font : Painter.interfaceFont(look)
    let blank = box.height - (font.ascender - font.descender)
    return surface.snapped(surface.size.height - box.minY - blank / 2 - font.ascender)
  }

  private mutating func draw(_ field: Field, on surface: Surface) {
    let context = surface.context
    let look = field.look
    let shown = field.before + field.selected + field.composition
    let line = Painter.line(shown + field.after, look, fonts: fonts)
    let start = widthOf(Painter.line(field.before, look, fonts: fonts))
    let end = widthOf(
      Painter.line(field.before + field.selected, look, fonts: fonts))
    let endOfTheComposition = widthOf(Painter.line(shown, look, fonts: fonts))
    let cursor = field.hasTheCursorBeforeTheSelection ? start : endOfTheComposition
    let box = field.box
    let hidden = max(0, cursor + pointsOfTheCursorOfAField - box.width)
    let left = surface.snapped(box.minX) - surface.snappedToTheLeft(hidden)
    let startOfTheSelection = surface.snappedToTheLeft(left + start)
    let endOfTheSelection = surface.snappedToTheLeft(left + end)
    context.saveGState()
    context.clip(to: surface.placed(box))
    context.setFillColor(field.selectionColor.drawn)
    context.fill(
      surface.placed(
        CGRect(
          x: startOfTheSelection, y: box.minY, width: endOfTheSelection - startOfTheSelection,
          height: box.height)))
    let color = field.color.drawn
    context.setFillColor(color)
    context.setStrokeColor(color)
    let baseline = baseline(of: look, in: box, on: surface)
    context.textMatrix = .identity
    InkedLine(line).draw(at: CGPoint(x: left, y: baseline), on: context)
    let underline = CGRect(
      x: endOfTheSelection, y: surface.size.height - baseline + 1,
      width: surface.snappedToTheLeft(left + endOfTheComposition) - endOfTheSelection, height: 1)
    context.fill(surface.placed(underline))
    context.setFillColor(field.cursorColor.drawn)
    context.fill(
      surface.placed(
        CGRect(
          x: surface.snappedToTheLeft(left + cursor), y: box.minY,
          width: pointsOfTheCursorOfAField, height: box.height)))
    context.restoreGState()
    inputPlace = CGRect(
      x: surface.snappedToTheLeft(left + min(end, cursor)), y: box.minY,
      width: pointsOfTheCursorOfAField, height: box.height)
  }

  private func draw(_ sign: Sign, on surface: Surface) {
    let context = surface.context
    let box = surface.placed(sign.box)
    let size = min(box.width, box.height)
    let thickness = max(1, size / 8)
    let start = .pi / 2 - Double(sign.step % UInt8(stepsOfATurn)) * 2 * .pi / stepsOfATurn
    context.setStrokeColor(sign.color.drawn)
    context.setLineWidth(thickness)
    context.addArc(
      center: CGPoint(x: box.midX, y: box.midY), radius: max(0, (size - thickness) / 2),
      startAngle: start, endAngle: start - 1.5 * .pi, clockwise: true)
    context.strokePath()
  }

  private func draw(_ cursor: Cursor, on surface: Surface) {
    let context = surface.context
    let size = CGSize(
      width: cell.points(cursor.cells * cell.width), height: cell.points(cell.height))
    let place = CGPoint(x: surface.snapped(cursor.place.x), y: surface.snapped(cursor.place.y))
    let whole = CGRect(origin: place, size: size)
    let thin = max(1 / cell.scale, min(pointsOfAThinCursor, size.height / 4))
    context.setFillColor(cursor.color.drawn)
    switch cursor.shape {
    case .block:
      context.fill(surface.placed(whole))
    case .bar:
      context.fill(
        surface.placed(CGRect(origin: place, size: CGSize(width: thin, height: size.height))))
    case .underline:
      context.fill(
        surface.placed(
          CGRect(x: place.x, y: whole.maxY - thin, width: size.width, height: thin)))
    case .outline:
      let line = max(1 / cell.scale, thin / 2)
      context.setStrokeColor(cursor.color.drawn)
      context.setLineWidth(line)
      context.stroke(surface.placed(whole).insetBy(dx: line / 2, dy: line / 2))
    }
  }
}
