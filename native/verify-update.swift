// Verify the exact feed and ZIP bytes with the public key compiled into the
// installed app. This verification stage never needs access to the Keychain.
import CryptoKit
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

guard CommandLine.arguments.count == 4 else {
    fail("Usage: swift verify-update.swift Info.plist appcast.xml archive.zip")
}
let urls = CommandLine.arguments.map { URL(fileURLWithPath: $0) }
let info = try PropertyListSerialization.propertyList(from: Data(contentsOf: urls[1]), format: nil)
guard let plist = info as? [String: Any], let encoded = plist["SUPublicEDKey"] as? String,
      let raw = Data(base64Encoded: encoded) else { fail("Missing Sparkle public key") }
let key = try Curve25519.Signing.PublicKey(rawRepresentation: raw)
let feed = try Data(contentsOf: urls[2])
let marker = Data("<!-- sparkle-signatures:\n".utf8)
guard let trailer = feed.range(of: marker, options: .backwards),
      let footer = String(data: feed[trailer.upperBound...], encoding: .utf8) else {
    fail("Missing appcast signature")
}
let lines = footer.components(separatedBy: "\n")
let prefix = "edSignature: "
guard lines.count == 4, lines[0].hasPrefix(prefix),
      lines[1] == "length: \(trailer.lowerBound)", lines[2] == "-->", lines[3].isEmpty,
      let signature = Data(base64Encoded: String(lines[0].dropFirst(prefix.count))),
      key.isValidSignature(signature, for: feed.prefix(trailer.lowerBound)) else {
    fail("Invalid appcast signature")
}

let xml = try XMLDocument(data: feed.prefix(trailer.lowerBound), options: .nodeLoadExternalEntitiesNever)
let entries = try xml.nodes(forXPath: "/rss/channel/item/enclosure")
let zip = try Data(contentsOf: urls[3], options: .mappedIfSafe)
guard entries.count == 1, let archive = entries.first as? XMLElement,
      archive.attribute(forName: "length")?.stringValue == String(zip.count),
      let field = archive.attribute(forName: "sparkle:edSignature")?.stringValue,
      let archiveSignature = Data(base64Encoded: field),
      key.isValidSignature(archiveSignature, for: zip) else {
    fail("Invalid update archive size or signature")
}
print("Verified Sparkle feed and ZIP signatures with the app’s public key.")
