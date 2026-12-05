// Posts Command plus a key to one process, flag included.
import AppKit
import CoreGraphics
import Foundation

// chord <pid> <virtual key code>
let pid = pid_t(CommandLine.arguments[1])!
let code = CGKeyCode(CommandLine.arguments[2])!
// Keys posted to a background app are dropped silently.
let front = NSWorkspace.shared.frontmostApplication
if front?.processIdentifier != pid {
    let name = front?.localizedName ?? "nothing"
    FileHandle.standardError.write("\(name) (\(front?.processIdentifier ?? 0)) is in front, not \(pid)\n".data(using: .utf8)!)
    exit(1)
}
let source = CGEventSource(stateID: .privateState)
for down in [true, false] {
    let event = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: down)!
    event.flags = .maskCommand
    event.postToPid(pid)
    usleep(30_000)
}
