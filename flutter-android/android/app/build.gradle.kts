plugins {
    id("com.android.application")
    id("kotlin-android")
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "com.vistaramuralis.app"
    // Flutter 3.50 / AGP 9.1: compileSdk 36, mínimo API 24.
    compileSdk = 36
    // O Flutter 3.50 pede o NDK 28.2.13676358, mas o repositório
    // do SDK dele não lista o pacote (o sdkmanager/Android CLI
    // diz "Package ndk not found") e o SDK Manager instalou a
    // 30.0.16248370. Fixa a versão instalada para o plugin não
    // tentar baixar a 28.2.13676358.
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "com.vistaramuralis.app"
        // Mínimo Android 7.0 (API 24), alvo Android 16 (API 36).
        minSdk = 24
        targetSdk = 36
        versionCode = 1
        versionName = "1.0.0"
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // kotlinOptions foi removido: o Kotlin 2.2+ só aceita
    // o bloco kotlin.compilerOptions (kotlinOptions dá erro
    // de compilação com o KGP 2.4.0).
    kotlin {
        compilerOptions {
            jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
        }
    }
}

flutter {
    source = "../.."
}
