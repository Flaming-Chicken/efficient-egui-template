// Minimal Android host: NativeActivity loads libapp.so (crates/app) built by cargo-ndk.
// Build with scripts/build-android.sh, or open this folder in Android Studio after running it once.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "android"
include(":app")
