#!/usr/bin/env swift
// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Renders the Beonux Calendar macOS AppIcon.icns using headless CoreGraphics + ImageIO.
// Usage: swift scripts/macos_icon.swift <output.icns>

import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

guard CommandLine.arguments.count == 2 else {
  FileHandle.standardError.write(Data("usage: macos_icon.swift <output.icns>\n".utf8))
  exit(2)
}

let outputURL = URL(fileURLWithPath: CommandLine.arguments[1])

// Standard Apple ICNS PNG chunk types covering 16x16 through 512x512@2x (1024px).
let iconEntries: [(type: String, pixels: Int)] = [
  ("icp4", 16),
  ("icp5", 32),
  ("icp6", 64),
  ("ic07", 128),
  ("ic08", 256),
  ("ic09", 512),
  ("ic10", 1024),
  ("ic11", 32),
  ("ic12", 64),
  ("ic13", 256),
  ("ic14", 512),
]

func renderIconPNG(pixels: Int) -> Data? {
  guard let colorSpace = CGColorSpace(name: CGColorSpace.sRGB),
    let context = CGContext(
      data: nil,
      width: pixels,
      height: pixels,
      bitsPerComponent: 8,
      bytesPerRow: 0,
      space: colorSpace,
      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    )
  else {
    return nil
  }

  let size = CGFloat(pixels)
  let inset = size * 0.08
  let cardRect = CGRect(x: inset, y: inset, width: size - inset * 2, height: size - inset * 2)
  let radius = cardRect.width * 0.22

  // DUSK background (#0D0D18) with subtle edge rim (#7E80A8).
  let background = CGPath(roundedRect: cardRect, cornerWidth: radius, cornerHeight: radius, transform: nil)
  context.setFillColor(red: 13.0 / 255.0, green: 13.0 / 255.0, blue: 24.0 / 255.0, alpha: 1.0)
  context.addPath(background)
  context.fillPath()

  context.setStrokeColor(red: 126.0 / 255.0, green: 128.0 / 255.0, blue: 168.0 / 255.0, alpha: 0.45)
  context.setLineWidth(max(size * 0.015, 1.0))
  context.addPath(background)
  context.strokePath()

  // Beonux `b` symbol on a 16x16 grid in DUSK accent (#ACB2FF), flipped to top-down coordinates.
  let glyphSize = cardRect.width * 0.58
  let originX = cardRect.midX - glyphSize / 2.0
  let originY = cardRect.midY - glyphSize / 2.0
  let scale = glyphSize / 16.0

  func flippedRect(x: CGFloat, y: CGFloat, width: CGFloat, height: CGFloat) -> CGRect {
    CGRect(
      x: originX + x * scale,
      y: originY + (16.0 - y - height) * scale,
      width: width * scale,
      height: height * scale
    )
  }

  context.setFillColor(red: 172.0 / 255.0, green: 178.0 / 255.0, blue: 255.0 / 255.0, alpha: 1.0)

  let stem = CGPath(
    roundedRect: flippedRect(x: 2.504, y: 0.48, width: 2.225, height: 10.655),
    cornerWidth: 1.112 * scale,
    cornerHeight: 1.112 * scale,
    transform: nil
  )
  context.addPath(stem)
  context.fillPath()

  let bowl = CGMutablePath()
  bowl.addRoundedRect(
    in: flippedRect(x: 2.504, y: 4.526, width: 10.992, height: 10.993),
    cornerWidth: 4.1 * scale,
    cornerHeight: 4.1 * scale
  )
  bowl.addRoundedRect(
    in: flippedRect(x: 4.729, y: 6.752, width: 6.542, height: 6.541),
    cornerWidth: 2.15 * scale,
    cornerHeight: 2.15 * scale
  )
  context.addPath(bowl)
  context.fillPath(using: .evenOdd)

  guard let image = context.makeImage() else { return nil }
  let pngData = NSMutableData()
  guard let destination = CGImageDestinationCreateWithData(
    pngData,
    UTType.png.identifier as CFString,
    1,
    nil
  ) else {
    return nil
  }
  CGImageDestinationAddImage(destination, image, nil)
  guard CGImageDestinationFinalize(destination) else { return nil }
  return pngData as Data
}

func bigEndianBytes(_ value: UInt32) -> Data {
  var swapped = value.bigEndian
  return Data(bytes: &swapped, count: 4)
}

var renderedBySize: [Int: Data] = [:]
var body = Data()
for entry in iconEntries {
  let png: Data
  if let cached = renderedBySize[entry.pixels] {
    png = cached
  } else {
    guard let created = renderIconPNG(pixels: entry.pixels) else {
      FileHandle.standardError.write(Data("failed to render \(entry.pixels)px icon\n".utf8))
      exit(1)
    }
    renderedBySize[entry.pixels] = created
    png = created
  }
  body.append(Data(entry.type.utf8))
  body.append(bigEndianBytes(UInt32(8 + png.count)))
  body.append(png)
}

var icns = Data("icns".utf8)
icns.append(bigEndianBytes(UInt32(8 + body.count)))
icns.append(body)
try icns.write(to: outputURL)
