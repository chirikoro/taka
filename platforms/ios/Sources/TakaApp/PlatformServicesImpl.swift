import Foundation
import UIKit

// `TakaCore` re-exports the uniffi-bindgen generated Swift module.
import TakaCore

final class PlatformServicesImpl: PlatformServices {
    func deviceInfo() throws -> DeviceInfo {
        let device = UIDevice.current
        return DeviceInfo(
            model: device.model,
            osVersion: "\(device.systemName) \(device.systemVersion)"
        )
    }

    func preferredLanguage() throws -> String {
        Locale.current.language.languageCode?.identifier ?? "en"
    }

    func log(message: String) {
        NSLog("[taka] %@", message)
    }

    static func bootstrap() {
        installPlatform(services: PlatformServicesImpl())
    }
}
