import Sparkle
import SwiftUI

/// Sparkle owns the schedule and stores the user's automatic check preference.
final class AppUpdates: NSObject, ObservableObject, SPUUpdaterDelegate, SPUStandardUserDriverDelegate {
    private weak var app: App?
    private var controller: SPUStandardUpdaterController!
    @Published private var pendingInstall: (() -> Void)?
    private var reminder = false
    @Published private(set) var canCheck = false
    var waiting: Bool { pendingInstall != nil }

    init?(app: App) {
        guard app.options.bundled, !app.options.background, !Bundled.isDevelopment,
              Bundle.main.object(forInfoDictionaryKey: "SUFeedURL") != nil else { return nil }
        self.app = app
        super.init()
        controller = SPUStandardUpdaterController(startingUpdater: true, updaterDelegate: self, userDriverDelegate: self)
        controller.updater.publisher(for: \.canCheckForUpdates).assign(to: &$canCheck)
    }

    var automatic: Bool {
        get { controller.updater.automaticallyChecksForUpdates }
        set {
            objectWillChange.send()
            controller.updater.automaticallyChecksForUpdates = newValue
        }
    }

    @objc func check() {
        guard canCheck, !waiting else { return }
        reminder = false
        controller.checkForUpdates(nil)
    }

    func addItem(to menu: NSMenu) {
        menu.addItem(withTitle: "Check for Updates", action: #selector(check), keyEquivalent: "").target = self
    }

    // Scheduled alerts can otherwise take keyboard focus from a full-screen guest.
    var supportsGentleScheduledUpdateReminders: Bool { true }

    func standardUserDriverShouldHandleShowingScheduledUpdate(_ update: SUAppcastItem,
                                                               andInImmediateFocus immediateFocus: Bool) -> Bool {
        app?.library?.isVisible == true
    }

    func standardUserDriverWillHandleShowingUpdate(_ handleShowingUpdate: Bool, forUpdate update: SUAppcastItem,
                                                  state: SPUUserUpdateState) {
        reminder = !handleShowingUpdate
    }

    func standardUserDriverWillFinishUpdateSession() {
        reminder = false
        pendingInstall = nil
    }

    func libraryShown() {
        if reminder { check() }
    }

    // A normal Quit cancels disk creation and powers off Linux. An update must
    // wait for both to finish on their own before asking macOS to terminate us.
    func updater(_ updater: SPUUpdater, shouldPostponeRelaunchForUpdate item: SUAppcastItem,
                 untilInvokingBlock installHandler: @escaping () -> Void) -> Bool {
        guard app?.busyForUpdate == true else { return false }
        pendingInstall = installHandler
        return true
    }

    @discardableResult
    func installIfReady() -> Bool {
        guard let pendingInstall, app?.busyForUpdate == false else { return false }
        self.pendingInstall = nil
        pendingInstall()
        return true
    }
}

extension AppUpdates: NSMenuItemValidation {
    func validateMenuItem(_ item: NSMenuItem) -> Bool { canCheck && !waiting }
}

struct UpdatesSection: View {
    @ObservedObject var updates: AppUpdates

    var body: some View {
        SettingsGroup("Updates") {
            LabeledContent("Underlay " + (Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")) {
                Button("Check for Updates") { updates.check() }.disabled(!updates.canCheck || updates.waiting)
            }
            Toggle("Automatically check for updates", isOn: $updates.automatic)
            if updates.waiting {
                Text("Underlay will update after disk setup finishes and Linux powers off.")
            }
        }
    }
}
