import AppKit

func complain(_ sentence: String) {
  FileHandle.standardError.write(Data("hanji: \(sentence)\n".utf8))
}

func serviceOfMacOS(for app: OnlyOneApp) -> ServiceOfMacOS? {
  do throws(ServiceFailure) {
    return try ServiceOfMacOS(of: Bundle.main.bundleURL, named: app.identifier)
  } catch {
    complain("the service of the quick terminal is not offered: \(error)")
    return nil
  }
}

do throws(CommandFailure) {
  switch try Command(Array(CommandLine.arguments.dropFirst())) {
  case .version:
    print(try versionLine(of: .main))
  case .draw(let order):
    do throws(DrawFailure) {
      FileHandle.standardOutput.write(try carryOut(order))
    } catch {
      switch error {
      case .notRead(let cause): complain("the file of the messages was not read: \(cause)")
      case .notUnderstood(let cause): complain("a message was not understood: \(cause)")
      case .noPicture: complain("the file holds no picture")
      case .noBitmap: complain("macOS gave no bitmap for the picture")
      case .notWritten(let cause): complain("the image was not written: \(cause)")
      }
      exit(1)
    }
  case .forTheApp(let arguments):
    do throws(AppProgramFailure) {
      exit(try AppProgram(besideTheProgramOf: .main).answer(to: arguments))
    } catch {
      switch error {
      case .noFolder: complain("the folder of the program was not found")
      case .noAppThatCanBeRun:
        complain("the folder of the program holds no hanji-app that can be run")
      case .notStarted(let cause): complain("hanji-app was not started: \(cause)")
      }
      exit(1)
    }
  case .window(let arguments):
    let application = ApplicationOfHanji.shared
    application.setActivationPolicy(.regular)
    let only = Bundle.main.bundleIdentifier.map(OnlyOneApp.init)
    if let only, let running = only.appThatRuns() {
      guard only.handOver(to: running, arguments) else {
        complain("the window of the running hanji was not brought to the front")
        exit(1)
      }
      exit(0)
    }
    signal(SIGPIPE, SIG_IGN)
    UserDefaults.standard.register(defaults: ["ApplePressAndHoldEnabled": false])
    do throws(AppProgramFailure) {
      let desk = Desk(
        app: try AppProgram(besideTheProgramOf: .main), arguments: arguments,
        clipboard: Clipboard(board: .general))
      if let only {
        only.tell(desk)
        desk.notify(through: NotifierOfMacOS())
      }
      let service = only.flatMap { serviceOfMacOS(for: $0) }
      let quickTerminal = QuickTerminal { service?.key() }
      desk.stand(beside: quickTerminal)
      (application as? ApplicationOfHanji)?.quickTerminal = quickTerminal
      if let service {
        service.tell(quickTerminal)
        let status = service.offer()
        if status != noErr {
          complain("macOS did not take the service of the quick terminal: \(status)")
        }
      }
      application.delegate = desk
      desk.start()
      application.run()
      switch desk.ending {
      case nil, .appEnded, .notTold: exit(0)
      case .notUnderstood(let cause):
        complain("a message of hanji-app was not understood: \(cause)")
        exit(1)
      }
    } catch {
      complain("the folder of the program was not found")
      exit(1)
    }
  }
} catch {
  switch error {
  case .drawTakesTwoFilesAndAScale:
    complain("--draw takes the file of the messages, the file of the image and a scale")
  case .buildWithoutAVersion:
    complain("this build holds no version")
  }
  exit(1)
}
