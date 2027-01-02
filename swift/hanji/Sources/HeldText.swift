import Foundation

let noText = NSRange(location: NSNotFound, length: 0)

struct TypedText: Equatable {
  let confirmed: String
  let composition: String

  private var held: NSString { (confirmed + composition) as NSString }

  var rangeOfTheComposition: NSRange {
    composition.isEmpty
      ? noText : NSRange(location: confirmed.utf16.count, length: composition.utf16.count)
  }

  func range(ofTheChosen part: NSRange) -> NSRange {
    let start = min(part.location, composition.utf16.count)
    let length = min(part.length, composition.utf16.count - start)
    return NSRange(location: confirmed.utf16.count + start, length: length)
  }

  func text(in range: NSRange) -> String? {
    let shared = NSIntersectionRange(range, NSRange(location: 0, length: held.length))
    return range.length > 0 && shared == range ? held.substring(with: range) : nil
  }

  func text(before letter: Int) -> String {
    held.substring(to: letter == NSNotFound ? 0 : min(letter, held.length))
  }

  func taking(_ given: TypedText, inPlaceOf range: NSRange) -> TypedText {
    let sofar = confirmed as NSString
    let replaced = NSIntersectionRange(range, NSRange(location: 0, length: sofar.length))
    return TypedText(
      confirmed: replaced.length == 0
        ? confirmed + given.confirmed
        : sofar.replacingCharacters(in: replaced, with: given.confirmed),
      composition: given.composition)
  }
}
