import AppKit

if CommandLine.arguments.dropFirst().first == "--version" {
  print("hanji-service \(Build.version) \(Build.commit)")
  exit(0)
}

let service = Service()
let application = NSApplication.shared
application.servicesProvider = service
service.watchForTheEndOfHanji()
application.run()
