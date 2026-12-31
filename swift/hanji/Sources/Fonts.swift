import AppKit

private let familiesWithoutASetting = ["Menlo", "Apple SD Gothic Neo"]
let sizeWithoutASetting: CGFloat = 14
private let leastRegularWeight = 5
private let lettersThatDifferMostInWidth = ["i", "l", "M", "W", "0"]
private let partOfTheSizeThatAWideLetterReachesUp: CGFloat = 0.88
private let conjoiningLetters: ClosedRange<Unicode.Scalar> = "\u{1100}"..."\u{11FF}"

struct Fitting: Equatable {
  static let asItIs = Fitting(scaling: 1, offset: 0, lowering: 0)

  let scaling: CGFloat
  let offset: CGFloat
  let lowering: CGFloat
}

struct CellSize: Equatable {
  let width: Int
  let height: Int
  let baseline: Int
  let scale: CGFloat

  func points(_ pixels: Int) -> CGFloat {
    CGFloat(pixels) / scale
  }

  func fitting(_ width: CGFloat, cells: Int, size: CGFloat) -> Fitting {
    let room = points(cells * self.width)
    if width > room + points(1) {
      return Fitting(scaling: room / width, offset: 0, lowering: 0)
    }
    guard cells > 1, width < room else {
      return .asItIs
    }
    let scaling = min(room / width, points(height) / size)
    let pixelsOfTheSize = size * scaling * scale
    let reachUp = partOfTheSizeThatAWideLetterReachesUp * pixelsOfTheSize
    let aboveTheRow = reachUp - CGFloat(baseline)
    let belowTheRow = pixelsOfTheSize - reachUp - CGFloat(height - baseline)
    return Fitting(
      scaling: scaling, offset: (room - width * scaling) / 2,
      lowering: (max(0, aboveTheRow) - max(0, belowTheRow)).rounded() / scale)
  }
}

struct Face {
  let font: NSFont
  let isThickened: Bool
  let isSlanted: Bool
}

struct Family {
  let name: String
  let font: NSFont
  let letters: CharacterSet

  init(name: String, font: NSFont) {
    self.name = name
    self.font = font
    letters = font.coveredCharacterSet
  }

  private init(name: String, font: NSFont, letters: CharacterSet) {
    self.name = name
    self.font = font
    self.letters = letters
  }

  @MainActor
  func sized(_ size: CGFloat) -> Family {
    Family(
      name: name, font: NSFontManager.shared.convert(font, toSize: size), letters: letters)
  }
}

func composed(_ text: String) -> String {
  text.unicodeScalars.contains { conjoiningLetters.contains($0) }
    ? text.precomposedStringWithCanonicalMapping : text
}

func widthOf(_ line: CTLine) -> CGFloat {
  CTLineGetBoundsWithOptions(line, []).width
}

func heightOfALine(of font: NSFont) -> CGFloat {
  font.ascender - font.descender + font.leading
}

private func hasLettersOfOneWidth(_ font: NSFont) -> Bool {
  let letters = CharacterSet(charactersIn: lettersThatDifferMostInWidth.joined())
  guard font.coveredCharacterSet.isSuperset(of: letters) else {
    return false
  }
  let widths = lettersThatDifferMostInWidth.map { letter in
    widthOf(
      CTLineCreateWithAttributedString(
        NSAttributedString(string: letter, attributes: [.font: font])))
  }
  return Set(widths).count == 1
}

@MainActor
func familiesOfOneWidth() -> [String] {
  let manager = NSFontManager.shared
  return manager.availableFontFamilies.filter { name in
    let font = manager.font(
      withFamily: name, traits: [], weight: leastRegularWeight, size: sizeWithoutASetting)
    return font.map(hasLettersOfOneWidth) == true
  }
}

@MainActor
struct Fonts {
  let first: Family
  let others: [Family]

  init(families: [String], size: CGFloat) {
    let described = Fonts.installed(families, size: size)
    let found =
      described.isEmpty ? Fonts.installed(familiesWithoutASetting, size: size) : described
    let ofTheSystem = NSFont.monospacedSystemFont(ofSize: size, weight: .regular)
    first = found.first ?? Family(name: ofTheSystem.fontName, font: ofTheSystem)
    others = Array(found.dropFirst())
  }

  private init(first: Family, others: [Family]) {
    self.first = first
    self.others = others
  }

  private static func installed(_ names: [String], size: CGFloat) -> [Family] {
    let manager = NSFontManager.shared
    let known = Set(manager.availableFontFamilies)
    return names.filter(known.contains).compactMap { name in
      manager.font(withFamily: name, traits: [], weight: leastRegularWeight, size: size).map {
        Family(name: name, font: $0)
      }
    }
  }

  var names: [String] {
    [first.name] + others.map(\.name)
  }

  func sized(_ size: CGFloat) -> Fonts {
    Fonts(first: first.sized(size), others: others.map { $0.sized(size) })
  }

  func cell(at scale: CGFloat) -> CellSize {
    let letter = CTLineCreateWithAttributedString(
      NSAttributedString(string: "M", attributes: [.font: first.font]))
    return CellSize(
      width: max(1, Int((widthOf(letter) * scale).rounded())),
      height: max(1, Int((heightOfALine(of: first.font) * scale).rounded(.up))),
      baseline: Int(((first.font.ascender + first.font.leading / 2) * scale).rounded()),
      scale: scale)
  }

  func face(for text: String, _ style: Style) -> Face {
    let manager = NSFontManager.shared
    var font = fontThatHas(text)
    var isThickened = false
    var isSlanted = false
    if style.bold {
      font = manager.convert(font, toHaveTrait: .boldFontMask)
      isThickened = !manager.traits(of: font).contains(.boldFontMask) && !hasColors(font)
    }
    if style.italic {
      font = manager.convert(font, toHaveTrait: .italicFontMask)
      isSlanted = !manager.traits(of: font).contains(.italicFontMask)
    }
    return Face(font: font, isThickened: isThickened, isSlanted: isSlanted)
  }

  private func fontThatHas(_ text: String) -> NSFont {
    let letters = CharacterSet(text.unicodeScalars)
    let family = ([first] + others).first { $0.letters.isSuperset(of: letters) }
    if let family {
      return family.font
    }
    let whole = CFRange(location: 0, length: text.utf16.count)
    return CTFontCreateForString(first.font, text as CFString, whole) as NSFont
  }

  private func hasColors(_ font: NSFont) -> Bool {
    CTFontGetSymbolicTraits(font).contains(.traitColorGlyphs)
  }
}
