import AppKit

private let partOfTheSizeInAThickerStroke: CGFloat = 0.04
private let mostBytesOfAnEmptyLine = 1300
private let mostBytesOfARun = 1400
private let mostBytesOfAGlyph = 48
private let thickerStroke = NSAttributedString.Key("hanji.thicker-stroke")
private let colorOfTheContext = NSAttributedString.Key(
  kCTForegroundColorFromContextAttributeName as String)

private struct ThickenedRun {
  let run: CTRun
  let stroke: CGFloat

  init?(_ run: CTRun) {
    let attributes = CTRunGetAttributes(run) as NSDictionary
    guard let stroke = attributes[thickerStroke] as? CGFloat else {
      return nil
    }
    self.run = run
    self.stroke = stroke
  }
}

func attributed(_ text: String, in face: Face) -> NSAttributedString {
  let letters = NSMutableAttributedString(
    string: text, attributes: [.font: face.font, colorOfTheContext: true])
  if face.isThickened {
    letters.addAttribute(
      thickerStroke, value: face.font.pointSize * partOfTheSizeInAThickerStroke,
      range: NSRange(location: 0, length: letters.length))
  }
  return letters
}

func mostBytes(of line: CTLine) -> Int {
  mostBytesOfAnEmptyLine + mostBytesOfARun * CFArrayGetCount(CTLineGetGlyphRuns(line))
    + mostBytesOfAGlyph * CTLineGetGlyphCount(line)
}

struct InkedLine {
  let line: CTLine
  private var thickened: [ThickenedRun] = []

  init(_ line: CTLine) {
    self.line = line
    if let runs = CTLineGetGlyphRuns(line) as? [CTRun] {
      thickened = runs.compactMap(ThickenedRun.init)
    }
  }

  func draw(at place: CGPoint, on context: CGContext) {
    context.textPosition = place
    CTLineDraw(line, context)
    guard !thickened.isEmpty else {
      return
    }
    context.saveGState()
    context.setTextDrawingMode(.stroke)
    for part in thickened {
      context.setLineWidth(part.stroke)
      context.textPosition = place
      CTRunDraw(part.run, context, CFRange(location: 0, length: 0))
    }
    context.restoreGState()
  }
}
