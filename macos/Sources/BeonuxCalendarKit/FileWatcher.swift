// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Darwin
import Foundation

/// Watches the calendar directory for external file changes (for example from the CLI).
public final class FileWatcher: @unchecked Sendable {
  private let queue = DispatchQueue(label: "org.beonux.calendar.watcher")
  private var source: DispatchSourceFileSystemObject?
  private var descriptor: Int32 = -1

  /// Starts watching `directory` and invokes `onChange` on the main queue when writes occur.
  public init(directory: URL, onChange: @escaping @Sendable () -> Void) {
    try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let fileDescriptor = open(directory.path, O_EVTONLY)
    guard fileDescriptor >= 0 else { return }
    self.descriptor = fileDescriptor
    let source = DispatchSource.makeFileSystemObjectSource(
      fileDescriptor: fileDescriptor,
      eventMask: [.write, .rename, .delete, .extend],
      queue: queue
    )
    source.setEventHandler {
      DispatchQueue.main.async {
        onChange()
      }
    }
    source.setCancelHandler {
      close(fileDescriptor)
    }
    self.source = source
    source.resume()
  }

  deinit {
    source?.cancel()
  }
}
