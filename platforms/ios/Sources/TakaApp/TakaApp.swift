import SwiftUI

// `TakaCore` is the SwiftPM target containing the uniffi-bindgen generated
// bindings. The `taka_ios_main` symbol is exported by `taka-hello` (cdylib).
@_silgen_name("taka_ios_main")
func taka_ios_main()

@main
struct TakaApp: App {
    init() {
        // Register the platform-services implementation BEFORE Rust takes
        // over the main thread. Once `taka_ios_main` runs, Slint owns the
        // event loop.
        PlatformServicesImpl.bootstrap()
        DispatchQueue.global(qos: .userInteractive).async {
            taka_ios_main()
        }
    }
    var body: some Scene {
        WindowGroup {
            // Slint renders into its own UIWindow; SwiftUI just needs a
            // placeholder so UIApplication starts up.
            Color.black.ignoresSafeArea()
        }
    }
}
