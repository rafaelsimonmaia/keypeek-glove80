#!/usr/bin/swift
import AppKit
import Foundation

guard CommandLine.arguments.count >= 2 else {
    fputs("Usage: export_modifier_icons.swift <output-dir>\n", stderr)
    exit(1)
}

let outDir = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: outDir, withIntermediateDirectories: true)

// ~22pt matches phosphor symbol font (0.33 * default key size 60 ≈ 20px).
let pointSize: CGFloat = 22
let symbols = ["control", "option", "shift", "command"]

for name in symbols {
    guard let base = NSImage(systemSymbolName: name, accessibilityDescription: nil) else {
        fputs("Failed to load SF Symbol: \(name)\n", stderr)
        exit(1)
    }

    let config = NSImage.SymbolConfiguration(pointSize: pointSize, weight: .semibold)
        .applying(NSImage.SymbolConfiguration(hierarchicalColor: .white))
    guard let image = base.withSymbolConfiguration(config) else {
        fputs("Failed to configure SF Symbol: \(name)\n", stderr)
        exit(1)
    }

    let canvas = NSSize(width: 64, height: 64)
    let output = NSImage(size: canvas)
    output.lockFocus()
    NSColor.clear.set()
    NSRect(origin: .zero, size: canvas).fill()

    let aspect = min(canvas.width / image.size.width, canvas.height / image.size.height)
    let drawSize = NSSize(width: image.size.width * aspect, height: image.size.height * aspect)
    let origin = NSPoint(
        x: (canvas.width - drawSize.width) / 2,
        y: (canvas.height - drawSize.height) / 2
    )
    image.draw(in: NSRect(origin: origin, size: drawSize))
    output.unlockFocus()

    guard let tiff = output.tiffRepresentation,
          let rep = NSBitmapImageRep(data: tiff),
          let png = rep.representation(using: .png, properties: [:]) else {
        fputs("Failed to encode PNG: \(name)\n", stderr)
        exit(1)
    }

    let path = outDir.appendingPathComponent("\(name).png")
    try png.write(to: path)
    print("Wrote \(path.path)")
}
