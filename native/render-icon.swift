import AppKit

// Use Spellbook's own vector engraving at every density.
guard let seal = NSImage(contentsOfFile: CommandLine.arguments[1]) else {
    fatalError("Could not load the Spellbook seal")
}
let output = URL(fileURLWithPath: CommandLine.arguments[2], isDirectory: true)
let canvas: CGFloat = 1024
let tile = NSRect(x: 100, y: 100, width: 824, height: 824)
let radius: CGFloat = 185
let shape = NSBezierPath(roundedRect: tile, xRadius: radius, yRadius: radius)
let midnight = NSGradient(
    starting: NSColor(srgbRed: 0.18, green: 0.18, blue: 0.58, alpha: 1),
    ending: NSColor(srgbRed: 0.018, green: 0.033, blue: 0.13, alpha: 1)
)!

func drawIcon(pixels: Int) {
    let scale = CGFloat(pixels) / canvas
    let context = NSGraphicsContext.current!
    context.cgContext.scaleBy(x: scale, y: scale)
    context.imageInterpolation = .high
    shape.addClip()
    midnight.draw(in: tile, angle: -75)

    // Enlarge the skull at small Dock and Finder sizes.
    let side: CGFloat = pixels <= 64 ? 850 : 760
    let inset = (canvas - side) / 2
    seal.draw(in: NSRect(x: inset, y: inset, width: side, height: side))

    NSColor(white: 1, alpha: 0.22).setStroke()
    shape.lineWidth = 10
    shape.stroke()
}

for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = points * scale
        let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
            bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        drawIcon(pixels: pixels)
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 1 ? "" : "@2x"
        let file = "icon_\(points)x\(points)\(suffix).png"
        try bitmap.representation(using: .png, properties: [:])!.write(to: output.appendingPathComponent(file))
    }
}
