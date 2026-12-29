import Foundation

private let room = CGRect(x: 100, y: 50, width: 1600, height: 1000)
private let smallCell = CellSize(width: 8, height: 17, baseline: 13, scale: 1)
private let largeCell = CellSize(width: 48, height: 94, baseline: 74, scale: 2)

private func place(
  _ edge: EdgeOfTheScreen, _ percent: Double, in room: CGRect = room
) -> CGRect {
  PlaceAtAnEdge(edge: edge, percent: percent).frame(in: room, withRoomFor: smallCell)
}

let testsOfThePlace = [
  Test("The default") { () throws(TestFailure) in
    try expect(place(.top, 40), is: CGRect(x: 100, y: 650, width: 1600, height: 400))
  },
  Test("Each other edge") { () throws(TestFailure) in
    try expect(place(.bottom, 30), is: CGRect(x: 100, y: 50, width: 1600, height: 300))
    try expect(place(.left, 30), is: CGRect(x: 100, y: 50, width: 480, height: 1000))
    try expect(place(.right, 30), is: CGRect(x: 1220, y: 50, width: 480, height: 1000))
  },
  Test("A share that is no whole pixel") { () throws(TestFailure) in
    let cell = CellSize(width: 16, height: 34, baseline: 26, scale: 2)
    let frame = PlaceAtAnEdge(edge: .top, percent: 40).frame(
      in: CGRect(x: 0, y: 0, width: 1600, height: 1002), withRoomFor: cell)
    try expect(frame, is: CGRect(x: 0, y: 601.5, width: 1600, height: 400.5))
  },
  Test("Something of the system stands at the edge") { () throws(TestFailure) in
    let aboveTheDock = CGRect(x: 0, y: 80, width: 1600, height: 900)
    try expect(place(.bottom, 40, in: aboveTheDock).minY, is: 80)
    let underTheMenuBar = CGRect(x: 0, y: 0, width: 1600, height: 962)
    try expect(place(.top, 40, in: underTheMenuBar).maxY, is: 962)
  },
  Test("A small share and a large text") { () throws(TestFailure) in
    let frame = PlaceAtAnEdge(edge: .top, percent: 10).frame(in: room, withRoomFor: largeCell)
    try expect(frame.height, is: 235)
  },
  Test("A small share at the left edge") { () throws(TestFailure) in
    let frame = PlaceAtAnEdge(edge: .left, percent: 10).frame(in: room, withRoomFor: largeCell)
    try expect(frame.width, is: 480)
  },
  Test("The screen has less room than 5 rows") { () throws(TestFailure) in
    let cell = CellSize(width: 43, height: 84, baseline: 66, scale: 1)
    let low = CGRect(x: 0, y: 0, width: 1600, height: 300)
    let frame = PlaceAtAnEdge(edge: .top, percent: 10).frame(in: low, withRoomFor: cell)
    try expect(frame, is: low)
  },
]
