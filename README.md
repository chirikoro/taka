# Taka

Rustで書いた1つのアプリを、Android(裏でKotlin)とiOS(裏でSwift)、それにデスクトップで動かすためのフレームワークです。**作業者はAndroid用とiOS用でコードを書き分ける必要がありません。**

- ビジネスロジック・非同期処理・UI: **Rust** で1度だけ書く
- 端末固有の機能(カメラ、通知、ロケール、ログ など): プラットフォーム側を **Kotlin / Swift** で実装し、Rustからは共通のtrait経由で呼ぶ
- ブリッジ: [UniFFI](https://mozilla.github.io/uniffi-rs/) が KotlinとSwiftのバインディングを自動生成
- UI: [Slint](https://slint.dev/)。`.slint`ファイルでUIを宣言し、各プラットフォームでネイティブにレンダリング

## レイアウト

```
taka/
├── crates/
│   ├── taka-core/      # ビジネスロジック + UniFFI公開API + tokio runtime
│   └── taka-ui/        # Slint UI (`ui/app.slint`) + ロジックへの結線
├── examples/
│   └── hello/          # サンプルアプリ。lib(cdylib) + desktop bin
├── platforms/
│   ├── android/        # Gradle + Kotlin shell (NativeActivity)
│   └── ios/            # SwiftPM + Swift shell (UIApplicationMain)
└── scripts/
    ├── build-android.sh
    └── build-ios.sh
```

## アーキテクチャ

```
┌─────────────────────────────────────────────────────────┐
│ Rust (作業者が書く側)                                   │
│  ┌──────────┐   ┌──────────┐   ┌──────────────────────┐ │
│  │ taka-ui  │──▶│taka-core │──▶│ trait PlatformServices│ │
│  │ (Slint)  │   │ (logic)  │   │ (callback interface) │ │
│  └──────────┘   └──────────┘   └──────────┬───────────┘ │
└────────────────────────────────────────────┼────────────┘
                                             │ UniFFI
                          ┌──────────────────┴──────────────────┐
                          ▼                                     ▼
              ┌────────────────────┐              ┌────────────────────┐
              │ Kotlin (Android)   │              │ Swift (iOS)        │
              │ PlatformServices   │              │ PlatformServices   │
              │ Impl ─ Build/API   │              │ Impl ─ UIDevice    │
              └────────────────────┘              └────────────────────┘
```

- `taka-core` のすべての公開関数は `#[uniffi::export]` 経由でKotlin/Swiftから呼べる
- `PlatformServices` は `#[uniffi::export(with_foreign)]` の **callback interface** で、Rust→Kotlin/Swift方向の呼び出しに使う
- 起動時に各プラットフォームのShellが `installPlatform(...)` を呼んで実装を渡すと、以後Rustコードは何の `cfg` も書かずに端末情報やログを取得できる

## 主要API(`taka-core`)

```rust
#[uniffi::export]
pub fn greet(name: String) -> String;

#[uniffi::export(async_runtime = "tokio")]
pub async fn fetch_message(delay_ms: u64) -> Result<String, TakaError>;

#[uniffi::export(with_foreign)]
pub trait PlatformServices: Send + Sync {
    fn device_info(&self) -> Result<DeviceInfo, TakaError>;
    fn preferred_language(&self) -> Result<String, TakaError>;
    fn log(&self, message: String);
}
```

UniFFIが、これらをKotlinでは普通のクラスとsuspend fn、Swiftではclassとasync funcとして公開します。

## サンプル動作確認

### デスクトップ(Linux/macOS/Windows)

```bash
cargo run -p taka-hello
```

Slintのウィンドウが開き、入力欄に名前を入れて `Greet` を押すと挨拶が、`Fetch async message` を押すと250ms待ってからメッセージが表示されます。

### Android

依存:
- Android SDK 35 + NDK 27
- `cargo install cargo-ndk`
- `rustup target add aarch64-linux-android x86_64-linux-android`

```bash
./scripts/build-android.sh
# 生成物: platforms/android/app/build/outputs/apk/debug/app-debug.apk
```

Gradleが内部で:
1. `cargo ndk ... build -p taka-hello --features android` で各ABIの `.so` を生成
2. `cargo run -p taka-core --features bindgen --bin uniffi-bindgen` でKotlinバインディングを `build/generated/uniffi` に出力
3. `Kotlin の PlatformServicesImpl` を一緒にコンパイルしてAPK化

### iOS

依存:
- Xcode 15+
- `rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios`

```bash
./scripts/build-ios.sh
```

スクリプトが:
1. 各archの `libtaka_hello.a` をビルド
2. `uniffi-bindgen` でSwiftバインディングを `Sources/TakaCore/` に出力
3. `lipo` + `xcodebuild -create-xcframework` でXCFrameworkを作成

その後 `platforms/ios/` をXcodeで開き、`TakaApp` ターゲットをビルド/実行してください。

## 新しい機能を追加する時

1. **純粋なロジック** → `crates/taka-core/src/api.rs` に `#[uniffi::export]` で関数を追加
2. **端末固有の機能** → `crates/taka-core/src/platform.rs` の `PlatformServices` traitにメソッドを追加し、`platforms/android/.../PlatformServicesImpl.kt` と `platforms/ios/.../PlatformServicesImpl.swift` で実装
3. **UI変更** → `crates/taka-ui/ui/app.slint` を編集し、必要に応じて `crates/taka-ui/src/lib.rs` でコールバックを結線

すべて変更後、ビルドスクリプトを再実行するだけで Android/iOS の両方に反映されます。

## ステータス

このリポジトリはフレームワークの **スキャフォールド** です。Rust側のコアとUIランタイム、両プラットフォームのshellは構造として揃っており、デスクトップでは `cargo run` で動作します。Android/iOSは実機ビルドにNDK/Xcodeが必要なので、手元の環境でビルドスクリプトを実行してください。
