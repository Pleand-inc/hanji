import AppKit
import QuartzCore

private let restBeforeThePause = Duration.milliseconds(64)
private let secondsBeforeAHiddenWindowLetsGo = 10.0

@MainActor
final class Frames: NSObject {
  private let content: NSView
  private let canvas: Canvas
  private let talk: Talk
  private var link: CADisplayLink?
  private var waiting: Picture?
  private var lastDrawn = ContinuousClock.now

  init(content: NSView, canvas: Canvas, talk: Talk) {
    self.content = content
    self.canvas = canvas
    self.talk = talk
  }

  var isRunning: Bool { link != nil }
  var isAtRest: Bool { link?.isPaused ?? true }

  func take(_ picture: Picture) {
    if let waiting {
      talk.tell(.drawn(Answer(number: waiting.number, done: false)))
    }
    waiting = picture
    if !isRunning {
      dropTheWaitingPicture()
    } else if isAtRest {
      drawTheWaitingPicture()
      link?.isPaused = false
    }
  }

  func start() {
    NSObject.cancelPreviousPerformRequests(
      withTarget: self, selector: #selector(letGoOfTheSurfaces), object: nil)
    link?.invalidate()
    let link = content.displayLink(target: self, selector: #selector(step(_:)))
    link.isPaused = true
    link.add(to: .main, forMode: .common)
    self.link = link
    drawTheWaitingPicture()
  }

  func restartIfRunning() {
    if isRunning {
      start()
      canvas.needsDisplay = true
    }
  }

  func stop() {
    guard isRunning else {
      return
    }
    link?.invalidate()
    link = nil
    dropTheWaitingPicture()
    perform(
      #selector(letGoOfTheSurfaces), with: nil, afterDelay: secondsBeforeAHiddenWindowLetsGo)
  }

  @objc private func letGoOfTheSurfaces() {
    if !canvas.isStill {
      canvas.removeFromSuperview()
    }
    canvas.forget()
  }

  @objc private func step(_ link: CADisplayLink) {
    if waiting != nil {
      drawTheWaitingPicture()
    } else if lastDrawn.duration(to: .now) > restBeforeThePause {
      link.isPaused = true
    }
  }

  private func dropTheWaitingPicture() {
    if let picture = waiting {
      waiting = nil
      talk.tell(.drawn(Answer(number: picture.number, done: false)))
    }
  }

  private func drawTheWaitingPicture() {
    guard let picture = waiting else {
      return
    }
    waiting = nil
    if !content.subviews.contains(canvas) {
      canvas.frame = content.bounds
      content.addSubview(canvas, positioned: .below, relativeTo: nil)
    }
    canvas.show(picture)
    canvas.displayIfNeeded()
    CATransaction.flush()
    lastDrawn = .now
    canvas.moveTheInputToItsPlace()
    talk.tell(.drawn(Answer(number: picture.number, done: true)))
  }
}
