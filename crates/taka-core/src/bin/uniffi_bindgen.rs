// Standalone CLI used by the Android/iOS build scripts to emit Kotlin and
// Swift bindings from the compiled UniFFI metadata. Build with:
//   cargo run -p taka-core --features bindgen --bin uniffi-bindgen -- ...
fn main() {
    uniffi::uniffi_bindgen_main()
}
