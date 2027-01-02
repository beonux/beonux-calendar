// swift-tools-version: 6.0
// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import PackageDescription

let package = Package(
  name: "BeonuxCalendar",
  platforms: [
    .macOS(.v14),
  ],
  products: [
    .library(name: "BeonuxCalendarKit", targets: ["BeonuxCalendarKit"]),
    .executable(name: "BeonuxCalendar", targets: ["BeonuxCalendar"]),
  ],
  targets: [
    .target(
      name: "BeonuxCalendarKit",
      path: "Sources/BeonuxCalendarKit"
    ),
    .executableTarget(
      name: "BeonuxCalendar",
      dependencies: ["BeonuxCalendarKit"],
      path: "Sources/BeonuxCalendar"
    ),
    .testTarget(
      name: "BeonuxCalendarTests",
      dependencies: ["BeonuxCalendarKit"],
      path: "Tests/BeonuxCalendarTests"
    ),
  ]
)
