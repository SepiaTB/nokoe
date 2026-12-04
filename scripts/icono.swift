import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

// Icono de la app: onda (audio) que se convierte en líneas (notas), sobre un
// degradado azul → morado (los colores de «Yo» y «Otros» en la interfaz).
let size = 1024
let space = CGColorSpace(name: CGColorSpace.sRGB)!
let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                    space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!

func rgb(_ hex: UInt32, _ a: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255,
            blue: CGFloat(hex & 0xff) / 255, alpha: a)
}

// Plantilla de macOS: el cuadrado ocupa 824 px centrados, con sombra suave.
let square = CGRect(x: 100, y: 100, width: 824, height: 824)
let shape = CGPath(roundedRect: square, cornerWidth: 186, cornerHeight: 186, transform: nil)

ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -10), blur: 28, color: rgb(0x000000, 0.35))
ctx.addPath(shape)
ctx.setFillColor(rgb(0x3d6fe0))
ctx.fillPath()
ctx.restoreGState()

ctx.saveGState()
ctx.addPath(shape)
ctx.clip()
let gradient = CGGradient(colorsSpace: space, colors: [rgb(0x3f86f5), rgb(0x5a63e6), rgb(0x8f4fd8)] as CFArray,
                          locations: [0, 0.5, 1])!
// CoreGraphics tiene el origen abajo: de arriba a la izquierda a abajo a la derecha.
ctx.drawLinearGradient(gradient, start: CGPoint(x: 100, y: 924), end: CGPoint(x: 924, y: 100), options: [])
// Brillo sutil arriba.
let shine = CGGradient(colorsSpace: space, colors: [rgb(0xffffff, 0.18), rgb(0xffffff, 0)] as CFArray,
                       locations: [0, 1])!
ctx.drawLinearGradient(shine, start: CGPoint(x: 512, y: 924), end: CGPoint(x: 512, y: 560), options: [])
ctx.restoreGState()

func capsule(_ rect: CGRect, _ color: CGColor) {
    let r = min(rect.width, rect.height) / 2
    ctx.addPath(CGPath(roundedRect: rect, cornerWidth: r, cornerHeight: r, transform: nil))
    ctx.setFillColor(color)
    ctx.fillPath()
}

let white = rgb(0xffffff)
let bar: CGFloat = 66
// Onda: tres barras verticales centradas en y = 512.
for (x, h) in [(199.0, 250.0), (305.0, 450.0), (411.0, 320.0)] {
    capsule(CGRect(x: x, y: 512 - h / 2, width: bar, height: h), white)
}
// Notas: tres líneas horizontales, la última más corta.
for (y, w) in [(626.0, 290.0), (479.0, 290.0), (332.0, 190.0)] {
    capsule(CGRect(x: 535, y: y - bar / 2 + 33, width: w, height: bar), rgb(0xffffff, 0.92))
}

let out = URL(fileURLWithPath: CommandLine.arguments[1])
let dest = CGImageDestinationCreateWithURL(out as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(dest, ctx.makeImage()!, nil)
CGImageDestinationFinalize(dest)
print("escrito \(out.path)")
