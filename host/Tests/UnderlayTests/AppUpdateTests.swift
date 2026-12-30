import AppKit
import Testing
@testable import Underlay

@Test @MainActor func updaterWaitsForDiskCleanupAndVMExit() throws {
    _ = NSApplication.shared
    let app = App(options: Options())
    let library = LibraryWindow()
    app.library = library
    #expect(!app.busyForUpdate)

    var setup = LibraryModel.Setup(machine: "linux", source: "Arch", desktop: .plasma, imported: false)
    let id = setup.beginWrite()
    let writer = try #require(id)
    library.model.setup = setup
    #expect(app.busyForUpdate)
    library.model.setup?.phase = .cancelling
    #expect(app.busyForUpdate)

    // The process remains owned until its termination handler completes.
    app.vm = Process()
    let finished = library.model.setup?.finishWrite(writer)
    #expect(finished == true)
    #expect(app.busyForUpdate)
    app.vm = nil
    #expect(!app.busyForUpdate)
}

@Test @MainActor func unbundledAndBackgroundLaunchesSkipTheUpdater() {
    var options = Options()
    #expect(AppUpdates(app: App(options: options)) == nil)
    options.background = true
    options.bundled = true
    #expect(AppUpdates(app: App(options: options)) == nil)
}
