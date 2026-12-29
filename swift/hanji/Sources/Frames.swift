import AppKit
import QuartzCore

private let restBeforeThePause = Duration.milliseconds(64)
private let secondsBeforeAHiddenWindowLetsGo = 10.0
private let refreshesUntilAChangeIsShown = 2
private let longestWaitForRefreshes = 0.1
private let secondsBetweenTwoLooks = 0.002
private let nameOfTheWait = "hanji.waitForRefreshes"

private final class Refreshes: NSObject {
  private(set) var count = 0

  @objc func add(_ link: CADisplayLink) {
    count += 1
  }
}

@MainActor
func showTheChangesOfTheLayers(in view: NSView) {
  CATransaction.flush()
  let refreshes = Refreshes()
  let link = view.displayLink(target: refreshes, selector: #selector(Refreshes.add(_:)))
  link.add(to: .main, forMode: .init(nameOfTheWait))
  let end = Date(timeIntervalSinceNow: longestWaitForRefreshes)
  var isWaiting = true
  while isWaiting {
    let event = NSApplication.shared.nextEvent(
      matching: [], until: Date(timeIntervalSinceNow: secondsBetweenTwoLooks),
      inMode: .init(nameOfTheWait), dequeue: false)
    isWaiting =
      event == nil && refreshes.count < refreshesUntilAChangeIsShown && Date.now < end
  }
  link.invalidate()
}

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

  func end() {
    link?.invalidate()
    link = nil
    waiting = nil
    NSObject.cancelPreviousPerformRequests(
      withTarget: self, selector: #selector(letGoOfTheSurfaces), object: nil)
    letGoOfTheSurfaces()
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
