// The Mac's pointer and Linux's, drawn on the display with the distance
// between them, for telling a guest cursor that tracks the Mac's from one
// that drifts: an acceleration curve makes the second look right in a
// photograph and wrong under a hand.
//
// While macOS has the pointer both cursors are real and should sit on top
// of each other. While the guest has it the Mac's cursor is parked and
// hidden, so its mark is where macOS's own acceleration, and this display's
// scale, would have carried it: the same deltas the app hands the guest,
// added up. The gain is how far the guest's cursor went for each point the
// Mac's would have, over the last half second; 1 is an exact match.
//
// Off unless UNDERLAY_CURSOR_DEBUG=1 or
//
//   defaults write io.github.seg6.underlay cursorDebug -bool YES
//
// which the app reads again every tick: the overlay comes and goes without
// a restart.
import AppKit

final class CursorDebug: NSView {
    static var enabled: Bool {
        if ProcessInfo.processInfo.environment["UNDERLAY_CURSOR_DEBUG"] == "1" { return true }
        return UserDefaults.standard.bool(forKey: "cursorDebug")
    }

    /// The guest's cursor's hot spot, in this view.
    var guest: () -> CGPoint? = { nil }
    /// macOS's pointer, in this view; only asked while the guest has not got it.
    var macPointer: () -> CGPoint? = { nil }
    /// Whether the guest has the pointer.
    var captured: () -> Bool = { false }

    /// Where the Mac's pointer would be, added up from the deltas sent.
    private var mac: CGPoint?
    private var wasCaptured: Bool?
    /// Where both were a moment ago, for the gain.
    private var samples: [(t: TimeInterval, mac: CGPoint, guest: CGPoint)] = []

    private static let window: TimeInterval = 0.5
    /// Below this the gain is noise: a hand that barely moved.
    private static let leastTravel: CGFloat = 60

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        wantsLayer = true
        layer?.zPosition = 40
        autoresizingMask = [.width, .height]
        isHidden = true
        let tick = Timer(timeInterval: 1 / 30, repeats: true) { [weak self] timer in
            guard let self else { timer.invalidate(); return }
            self.refresh()
        }
        // .common: redraw while a mouse button is held or a menu is open too.
        RunLoop.main.add(tick, forMode: .common)
    }

    required init?(coder: NSCoder) { fatalError() }

    /// Nothing here is clickable: the pointer and its buttons are the guest's.
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
    override var isOpaque: Bool { false }

    /// Motion the app is sending the guest, in the view's points.
    func moved(dx: CGFloat, dy: CGFloat) {
        guard !isHidden, captured() else { return }
        let from = mac ?? guest() ?? CGPoint(x: bounds.midX, y: bounds.midY)
        // The view's y grows upwards, an event's dy downwards.
        mac = clamp(CGPoint(x: from.x + dx, y: from.y - dy))
    }

    private func clamp(_ p: CGPoint) -> CGPoint {
        CGPoint(x: min(max(p.x, bounds.minX), bounds.maxX),
                y: min(max(p.y, bounds.minY), bounds.maxY))
    }

    private func refresh() {
        let on = CursorDebug.enabled
        if !on {
            if !isHidden { isHidden = true; mac = nil; samples.removeAll(); wasCaptured = nil }
            return
        }
        if isHidden { isHidden = false; mac = nil; samples.removeAll(); wasCaptured = nil }
        needsDisplay = true
    }

    override func draw(_ dirtyRect: NSRect) {
        let captured = self.captured()
        if wasCaptured != captured {
            wasCaptured = captured
            mac = nil
            samples.removeAll()
        }
        guard let guestPoint = guest() else { return }
        let macPoint = captured ? (mac ?? guestPoint) : macPointer()
        guard let macPoint else { return }

        let now = CACurrentMediaTime()
        samples.append((now, macPoint, guestPoint))
        samples.removeAll { now - $0.t > CursorDebug.window }

        draw(marker: macPoint, color: .systemOrange, label: "M")
        draw(marker: guestPoint, color: NSColor(Brand.accent), label: "L")
        let line = NSBezierPath()
        line.move(to: macPoint)
        line.line(to: guestPoint)
        line.lineWidth = 1
        NSColor.white.withAlphaComponent(0.55).setStroke()
        line.stroke()
        drawReadout(mac: macPoint, guest: guestPoint, captured: captured)
    }

    /// A ring, a dot and the lines of a crosshair, at a cursor's hot spot.
    private func draw(marker p: CGPoint, color: NSColor, label: String) {
        let r: CGFloat = 11
        let ring = NSBezierPath(ovalIn: NSRect(x: p.x - r, y: p.y - r, width: 2 * r, height: 2 * r))
        ring.lineWidth = 1.5
        color.setStroke()
        ring.stroke()
        let cross = NSBezierPath()
        cross.move(to: CGPoint(x: p.x - r - 6, y: p.y))
        cross.line(to: CGPoint(x: p.x - r + 2, y: p.y))
        cross.move(to: CGPoint(x: p.x + r - 2, y: p.y))
        cross.line(to: CGPoint(x: p.x + r + 6, y: p.y))
        cross.move(to: CGPoint(x: p.x, y: p.y - r - 6))
        cross.line(to: CGPoint(x: p.x, y: p.y - r + 2))
        cross.move(to: CGPoint(x: p.x, y: p.y + r - 2))
        cross.line(to: CGPoint(x: p.x, y: p.y + r + 6))
        cross.lineWidth = 1.5
        cross.stroke()
        let dot = NSBezierPath(ovalIn: NSRect(x: p.x - 1.5, y: p.y - 1.5, width: 3, height: 3))
        dot.fill()
        (" " + label + " " as NSString).draw(
            at: NSPoint(x: p.x + r + 4, y: p.y - r - 14),
            withAttributes: [.font: NSFont.monospacedSystemFont(ofSize: 10, weight: .semibold),
                             .foregroundColor: color])
    }

    private func drawReadout(mac: CGPoint, guest: CGPoint, captured: Bool) {
        let d = CGVector(dx: guest.x - mac.x, dy: guest.y - mac.y)
        var gain = "gain –"
        if let first = samples.first, samples.count > 1 {
            let travelled = CGVector(dx: mac.x - first.mac.x, dy: mac.y - first.mac.y)
            let guestTravelled = CGVector(dx: guest.x - first.guest.x, dy: guest.y - first.guest.y)
            let macDistance = hypot(travelled.dx, travelled.dy)
            if macDistance >= CursorDebug.leastTravel {
                let ratio = hypot(guestTravelled.dx, guestTravelled.dy) / macDistance
                gain = String(format: "gain %.2f", ratio)
            } else {
                gain = String(format: "gain – (%.0f of %.0f pt)", macDistance, CursorDebug.leastTravel)
            }
        }
        let one = String(format: "macOS %.0f,%.0f   Linux %.0f,%.0f   Δ %+.0f,%+.0f",
                         mac.x, mac.y, guest.x, guest.y, d.dx, d.dy)
        let two = captured ? "\(gain)   guest has the pointer"
                           : "\(gain)   macOS has the pointer"
        let style = NSMutableParagraphStyle()
        style.lineSpacing = 2
        let attributes: [NSAttributedString.Key: Any] = [
            .font: NSFont.monospacedSystemFont(ofSize: 11, weight: .medium),
            .foregroundColor: NSColor.white,
            .paragraphStyle: style,
        ]
        let text = (one + "\n" + two) as NSString
        let size = text.size(withAttributes: attributes)
        let box = NSRect(x: 12, y: bounds.maxY - size.height - 16, width: size.width + 16, height: size.height + 10)
        let background = NSBezierPath(roundedRect: box, xRadius: 6, yRadius: 6)
        NSColor.black.withAlphaComponent(0.72).setFill()
        background.fill()
        text.draw(in: box.insetBy(dx: 8, dy: 5), withAttributes: attributes)
    }
}
