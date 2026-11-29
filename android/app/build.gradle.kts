plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.{{crate_name}}"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.example.{{crate_name}}"
        // NativeActivity with Vulkan (wgpu) needs Android 8.0 or later.
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        // scripts/build-android.sh passes the workspace version from Cargo.toml.
        versionName = (project.findProperty("appVersion") as String?) ?: "0.1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }
}
