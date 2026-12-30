import Foundation
import Testing
@testable import Underlay

@Test func oldCapturesCannotOverwriteANewPreview() throws {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: url) }
    let old = PreviewSession()
    try old.save(Data([0]), to: url)
    old.cancel()
    try FileManager.default.removeItem(at: url)
    #expect(!old.active)
    try old.save(Data([1]), to: url)
    #expect(!FileManager.default.fileExists(atPath: url.path))
    try PreviewSession().save(Data([2]), to: url)
    try old.save(Data([1]), to: url)
    #expect(try Data(contentsOf: url) == Data([2]))
}

@Test func previewPreferenceDefaultsOnAndKeepsTheExistingKey() {
    let defaults = UserDefaults.standard
    let saved = defaults.object(forKey: "previews")
    defer { saved.map { defaults.set($0, forKey: "previews") } ?? defaults.removeObject(forKey: "previews") }
    defaults.removeObject(forKey: "previews")
    #expect(Config.previews)
    defaults.set(false, forKey: "previews")
    #expect(!Config.previews)
    Config.previews = true
    #expect(defaults.object(forKey: "previews") as? Bool == true)
}
