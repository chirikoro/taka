import org.gradle.api.tasks.Exec

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.taka.sample"
    compileSdk = 35
    ndkVersion = "27.0.12077973"

    defaultConfig {
        applicationId = "com.taka.sample"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    sourceSets {
        getByName("main") {
            // UniFFI-generated Kotlin bindings are written here by the
            // `:generateBindings` task below.
            kotlin.srcDirs("src/main/kotlin", "${layout.buildDirectory.get()}/generated/uniffi")
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.games:games-activity:3.0.5")
    implementation("net.java.dev.jna:jna:5.14.0@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.8.1")
}

// ---- Rust integration ----------------------------------------------------
// We invoke `cargo ndk` to build the .so for each ABI and `uniffi-bindgen`
// to emit Kotlin bindings. Both are wired into preBuild so every gradle
// build picks up the latest Rust changes.

val cargoTargets = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "x86_64"   to "x86_64-linux-android",
)

val rustWorkspace = file("${rootProject.projectDir}/../..")

val buildRust = tasks.register("buildRust") {
    group = "rust"
    description = "Build taka-hello (cdylib) for every Android ABI."
    doLast {
        val jniLibs = file("src/main/jniLibs")
        cargoTargets.forEach { (_, triple) ->
            exec {
                workingDir = rustWorkspace
                commandLine(
                    "cargo", "ndk",
                    "--target", triple,
                    "--platform", "26",
                    "--output-dir", jniLibs.absolutePath,
                    "build", "--release",
                    "-p", "taka-hello",
                    "--no-default-features", "--features", "android",
                )
            }
        }
    }
}

val generateBindings = tasks.register<Exec>("generateBindings") {
    group = "rust"
    description = "Generate Kotlin bindings from the compiled Rust library."
    workingDir = rustWorkspace
    val outDir = "${layout.buildDirectory.get()}/generated/uniffi"
    val lib = "${rustWorkspace}/target/aarch64-linux-android/release/libtaka_hello.so"
    commandLine(
        "cargo", "run", "--release",
        "-p", "taka-core", "--features", "bindgen",
        "--bin", "uniffi-bindgen", "--",
        "generate", "--library", lib,
        "--language", "kotlin",
        "--out-dir", outDir,
    )
    dependsOn(buildRust)
}

tasks.named("preBuild") { dependsOn(generateBindings) }
