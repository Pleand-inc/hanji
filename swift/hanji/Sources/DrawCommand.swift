import AppKit

enum DrawFailure: Error {
  case notRead(any Error)
  case notUnderstood(Malformed)
  case noPicture
  case noBitmap
  case notWritten(any Error)
}

struct DrawOrder: Equatable {
  let messages: String
  let image: String
  let scale: CGFloat
}

struct DrawnFile {
  let answers: Data
  let image: Data
}

@MainActor
func drawn(_ messages: Data, at scale: CGFloat) throws(DrawFailure) -> DrawnFile {
  var painter = Painter(scale: scale)
  var picture: Picture?
  var answers = Data()
  var incoming = Incoming()
  incoming.add(messages)
  do throws(Malformed) {
    while let message = try incoming.next() {
      switch message.kind {
      case 1:
        var reader = Reader(message.body)
        picture = try Picture(from: &reader)
        try reader.end()
      case 2:
        var reader = Reader(message.body)
        painter.use(try FontSettings(from: &reader))
        try reader.end()
        answers += ToApp.metrics(painter.metrics).message.bytes
      default:
        throw .kind(message.kind)
      }
    }
    try incoming.end()
  } catch {
    throw .notUnderstood(error)
  }
  guard let picture else {
    throw .noPicture
  }
  return DrawnFile(answers: answers, image: try image(of: picture, by: &painter))
}

@MainActor
func emptyBitmap(of pixels: NSSize) throws(DrawFailure) -> NSBitmapImageRep {
  let view = NSView(frame: NSRect(origin: .zero, size: pixels))
  let pointsOfTheScreen = view.convertFromBacking(NSRect(origin: .zero, size: pixels))
  guard
    let bitmap = view.bitmapImageRepForCachingDisplay(in: pointsOfTheScreen),
    bitmap.pixelsWide == Int(pixels.width), bitmap.pixelsHigh == Int(pixels.height)
  else {
    throw .noBitmap
  }
  bitmap.size = pixels
  return bitmap
}

@MainActor
private func image(of picture: Picture, by painter: inout Painter) throws(DrawFailure) -> Data {
  let scale = painter.cell.scale
  let pixels = NSSize(
    width: (picture.size.width * scale).rounded(),
    height: (picture.size.height * scale).rounded())
  guard
    let bitmap = try emptyBitmap(of: pixels).retagging(with: .sRGB),
    let context = NSGraphicsContext(bitmapImageRep: bitmap)?.cgContext
  else {
    throw .noBitmap
  }
  context.scaleBy(x: scale, y: scale)
  painter.draw(
    picture,
    on: Surface(
      context: context, size: CGSize(width: pixels.width / scale, height: pixels.height / scale),
      scale: scale))
  context.flush()
  guard let image = bitmap.representation(using: .png, properties: [:]) else {
    throw .noBitmap
  }
  return image
}

@MainActor
func carryOut(_ order: DrawOrder) throws(DrawFailure) -> Data {
  let messages: Data
  do {
    messages = try Data(contentsOf: URL(filePath: order.messages))
  } catch {
    throw .notRead(error)
  }
  let drawn = try drawn(messages, at: order.scale)
  do {
    try drawn.image.write(to: URL(filePath: order.image))
  } catch {
    throw .notWritten(error)
  }
  return drawn.answers
}
