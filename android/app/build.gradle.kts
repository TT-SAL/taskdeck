import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    alias(libs.plugins.android.application)
}

// The ABIs the build packages (bridge.md §12.1). The emulator job passes -Ptaskdeck.abis=x86_64.
val packagedAbis: List<String> = (providers.gradleProperty("taskdeck.abis").orNull ?: "arm64-v8a,armeabi-v7a,x86_64")
    .split(',').map { it.trim() }.filter { it.isNotEmpty() }
val rustTriples = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86_64" to "x86_64-linux-android",
)
require(packagedAbis.isNotEmpty() && packagedAbis.all { it in rustTriples }) { "taskdeck.abis: unknown ABI in $packagedAbis" }

android {
    namespace = "app.taskdeck.phone"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "app.taskdeck.phone"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk { abiFilters += packagedAbis }
    }

    flavorDimensions += "backend"
    productFlavors {
        // The device runtime. There is no `echo` flavour (status file, decision D1).
        create("full") { dimension = "backend" }
    }

    buildTypes {
        debug { }
        release {
            // Unsigned: the pull request's CI artifact and the rehearsal APK sign it later.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs { useLegacyPackaging = false }
    }
    // One universal APK: no splits are configured (the default), and no bundle is built.
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    // bridge.md §12.4, exactly.
    implementation(libs.kotlin.stdlib)
    implementation(libs.androidx.webkit)
    implementation(libs.rustls.platform.verifier)

    testImplementation(libs.junit)

    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.rules)
    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.test.uiautomator)
    androidTestImplementation(libs.androidx.test.espresso.core)
    androidTestImplementation(libs.androidx.test.espresso.web)
}

// ---------------------------------------------------------------------------------------------
// The Rust build (bridge.md §11.1, §12.1): `cargo ndk` from the repository root, one task per
// variant, its output a generated jniLibs source directory of the variant.
// ---------------------------------------------------------------------------------------------
abstract class CargoNdkTask @Inject constructor(private val execOps: ExecOperations) : DefaultTask() {
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val release: Property<Boolean>
    @get:Input abstract val features: ListProperty<String>
    @get:Input abstract val ndkPath: Property<String>
    @get:Internal abstract val repoRoot: DirectoryProperty

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val rustSources: ConfigurableFileCollection

    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val out = outputDir.get().asFile
        out.deleteRecursively()
        out.mkdirs()
        val cmd = mutableListOf("cargo", "ndk", "--platform", "26")
        abis.get().forEach { cmd += listOf("-t", it) }
        cmd += listOf("-o", out.absolutePath, "build", "--locked", "-p", "taskdeck-android")
        if (release.get()) cmd += "--release"
        features.get().takeIf { it.isNotEmpty() }?.let { cmd += listOf("--features", it.joinToString(",")) }
        execOps.exec {
            workingDir = repoRoot.get().asFile
            commandLine(cmd)
            environment("ANDROID_NDK_HOME", ndkPath.get())
            environment("PATH", System.getenv("PATH").orEmpty() + File.pathSeparator +
                System.getProperty("user.home") + "/.cargo/bin")
            // 16 KB pages (BRIDGE-PLAT-001), for the Android targets only.
            for (abi in abis.get()) {
                val triple = when (abi) {
                    "arm64-v8a" -> "aarch64-linux-android"
                    "armeabi-v7a" -> "armv7-linux-androideabi"
                    else -> "x86_64-linux-android"
                }
                environment("CARGO_TARGET_${triple.uppercase().replace('-', '_')}_RUSTFLAGS",
                    "-C link-arg=-Wl,-z,max-page-size=16384")
            }
        }
    }
}

androidComponents {
    onVariants { variant ->
        val cap = variant.name.replaceFirstChar { it.uppercase() }
        val isRelease = variant.buildType == "release"
        val rust = tasks.register<CargoNdkTask>("buildRust$cap") {
            group = "build"
            description = "cargo ndk build of libtaskdeck.so for ${variant.name}"
            abis.set(packagedAbis)
            release.set(isRelease)
            // fullDebug alone carries the test-only trust (device.md §11, plan §3.4); fullRelease and
            // the rehearsal APK pass no feature arguments (BRIDGE-GEN-011: never --no-default-features).
            features.set(if (isRelease) emptyList() else listOf("test-trust"))
            ndkPath.set(androidComponents.sdkComponents.ndkDirectory.map { it.asFile.absolutePath })
            val root = rootProject.layout.projectDirectory.dir("..")
            repoRoot.set(root)
            rustSources.from(
                root.asFileTree.matching {
                    include("crates/**", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/**")
                    exclude("**/target/**")
                },
            )
            outputDir.set(layout.buildDirectory.dir("rustJniLibs/${variant.name}"))
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(rust, CargoNdkTask::outputDir)
    }
}
