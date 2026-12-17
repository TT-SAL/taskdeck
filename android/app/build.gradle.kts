import com.android.build.api.variant.BuildConfigField
import java.security.MessageDigest
import java.util.Base64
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
        versionName = "2.0.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk { abiFilters += packagedAbis }
        manifestPlaceholders["appLabel"] = "TaskDeck"
    }

    // The rehearsal APK's throwaway key (bridge.md §12.1, plan §6.10 item 7): made by
    // `android/ci.sh rehearsal` in a temporary directory outside the repository for each build, and
    // handed over in environment variables only. Without them the rehearsal APK is built unsigned.
    val rehearsalStore = providers.environmentVariable("TASKDECK_REHEARSAL_KEYSTORE").orNull
    val rehearsalPassword = providers.environmentVariable("TASKDECK_REHEARSAL_PASSWORD").orNull
    signingConfigs {
        if (rehearsalStore != null && rehearsalPassword != null) {
            create("rehearsal") {
                storeFile = file(rehearsalStore)
                storeType = "PKCS12"
                storePassword = rehearsalPassword
                keyAlias = "rehearsal"
                keyPassword = rehearsalPassword
            }
        }
        // The test kit's own key (v2.0.1, bridge.md §12.1): public on purpose, committed with its
        // password, so that every build of the test app installs over the last one and keeps its
        // test boards (the owner downloads it on the phone; no cable). Anyone can sign a
        // "TaskDeck test" with it, which only ever holds test boards; it signs nothing else.
        create("testkit") {
            storeFile = file("testkit.p12")
            storeType = "PKCS12"
            storePassword = "taskdeck-test"
            keyAlias = "testkit"
            keyPassword = "taskdeck-test"
        }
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
        // The rehearsal APK (§12.1): the release build under app.taskdeck.phone.rehearsal, beside a
        // release install, with the same Rust build (no test-trust, no feature arguments).
        create("rehearsal") {
            initWith(getByName("release"))
            applicationIdSuffix = ".rehearsal"
            manifestPlaceholders["appLabel"] = "TaskDeck rehearsal"
            matchingFallbacks += "release"
            signingConfig = signingConfigs.findByName("rehearsal")
        }
        // The testkit APK (v2.0.1, the owner: a phone build to try fully offline, bridge.md §12.1): the
        // debug build, with test-trust, under app.taskdeck.phone.testkit so it never meets the owner's real
        // app. It is signed with the debug key (CI's per-runner throwaway; the owner installs it with
        // `adb install` and nothing else). Never for a real board: test-trust keeps keys in a file.
        // Named `kit`: the Android Gradle plugin refuses a build type whose name begins with
        // "test" (the first CI run: "BuildType names cannot start with 'test'").
        create("kit") {
            initWith(getByName("debug"))
            applicationIdSuffix = ".testkit"
            manifestPlaceholders["appLabel"] = "TaskDeck test"
            matchingFallbacks += "debug"
            signingConfig = signingConfigs.getByName("testkit")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs { useLegacyPackaging = false }
    }

    // bridge.md §19: the JVM unit tests read the crate's vector families as resources.
    sourceSets {
        getByName("test") { resources.directories += "../../crates/taskdeck-android/tests/vectors" }
    }

    // BuildConfig.PAGE_CSP (bridge.md §9.4, BRIDGE-CSP-001), written from checkPageCsp's output.
    buildFeatures { buildConfig = true }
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

// ---------------------------------------------------------------------------------------------
// The page (bridge.md §7.2, §7.3, §9.4, §9.6): copied into the APK's assets `page/`, and its policy
// checked against its one inline script by every build.
// ---------------------------------------------------------------------------------------------

// §9.4's policy, without `frame-ancestors 'none'` (the page's <meta>, S-01); `%H` is the script hash.
val metaPolicy = "default-src 'none'; script-src 'sha256-%H'; style-src 'unsafe-inline'; img-src 'self' blob:; " +
    "font-src 'none'; connect-src 'none'; media-src 'none'; object-src 'none'; frame-src 'none'; child-src 'none'; " +
    "worker-src 'none'; manifest-src 'none'; form-action 'none'; base-uri 'none'; require-trusted-types-for 'script'; " +
    "trusted-types taskdeck"

/** checkPageCsp (BRIDGE-CSP-002): fails unless the <meta> policy is §9.4's with the script's hash. */
abstract class CheckPageCspTask : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val page: RegularFileProperty
    @get:Input abstract val template: Property<String>
    @get:OutputFile abstract val headerPolicy: RegularFileProperty

    @TaskAction
    fun check() {
        val bytes = page.get().asFile.readBytes()
        // Byte positions: ISO-8859-1 maps each byte to one char.
        val text = String(bytes, Charsets.ISO_8859_1)
        val open = "<script>"
        val first = text.indexOf(open)
        if (first < 0 || text.indexOf(open, first + 1) >= 0) throw GradleException("checkPageCsp: the page must hold exactly one <script> without attributes")
        val start = first + open.length
        val end = text.indexOf("</script>", start)
        if (end < 0) throw GradleException("checkPageCsp: the page's <script> is not closed")
        val hash = Base64.getEncoder().encodeToString(MessageDigest.getInstance("SHA-256").digest(bytes.copyOfRange(start, end)))
        val want = template.get().replace("%H", hash)
        val meta = Regex("<meta http-equiv=\"Content-Security-Policy\" content=\"([^\"]*)\">").findAll(text).toList()
        if (meta.size != 1) throw GradleException("checkPageCsp: the page must hold exactly one Content-Security-Policy <meta>")
        val got = meta[0].groupValues[1]
        if (got != want) {
            throw GradleException("checkPageCsp: the page's <meta> policy is not bridge.md §9.4's for its script (sha256-$hash):\n  has  $got\n  want $want")
        }
        headerPolicy.get().asFile.writeText("$want; frame-ancestors 'none'")
    }
}

/** The page, PAGE_GUARD and the 28 sky symbols into `page/` (§7.2, §7.3, §9.6). */
abstract class PageAssetsTask : DefaultTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val pageDir: DirectoryProperty
    @get:Internal abstract val skyDir: DirectoryProperty
    @get:Input abstract val stems: ListProperty<String>
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val skyFiles: ConfigurableFileCollection
    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun copy() {
        val out = outputDir.get().asFile
        out.deleteRecursively()
        val page = File(out, "page/weather")
        page.mkdirs()
        for (name in listOf("index.html", "guard.js")) {
            val src = pageDir.file(name).get().asFile
            if (!src.isFile) throw GradleException("page assets: android/page/$name is missing")
            src.copyTo(File(out, "page/$name"))
        }
        for (stem in stems.get()) {
            val src = skyDir.file("$stem.svg").get().asFile
            if (!src.isFile) throw GradleException("page assets: weather_svgs_2/$stem.svg is missing (bridge.md §7.3)")
            src.copyTo(File(page, "$stem.svg"))
        }
    }
}

// bridge.md §7.3, in its order; the same set as AssetRules.SKY_STEMS.
val skyStems = listOf(
    "01d", "01n", "02d", "02n", "03d", "03n", "04", "15", "46", "09", "10", "47", "48", "49",
    "13", "50", "40d", "40n", "05d", "05n", "41d", "41n", "44d", "44n", "45d", "45n", "22", "11",
)

val checkPageCsp = tasks.register<CheckPageCspTask>("checkPageCsp") {
    group = "verification"
    description = "bridge.md §9.4: the page's <meta> policy carries its script's hash"
    page.set(rootProject.layout.projectDirectory.file("page/index.html"))
    template.set(metaPolicy)
    headerPolicy.set(layout.buildDirectory.file("pageCsp/header-policy.txt"))
}

val pageAssets = tasks.register<PageAssetsTask>("pageAssets") {
    group = "build"
    description = "the page, PAGE_GUARD and the 28 sky symbols into the APK's assets page/"
    val repo = rootProject.layout.projectDirectory.dir("..")
    pageDir.set(rootProject.layout.projectDirectory.dir("page"))
    skyDir.set(repo.dir("weather_svgs_2"))
    stems.set(skyStems)
    skyFiles.from(skyStems.map { repo.file("weather_svgs_2/$it.svg") })
    outputDir.set(layout.buildDirectory.dir("pageAssets"))
    dependsOn(checkPageCsp)
}

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(pageAssets, PageAssetsTask::outputDir)
        variant.buildConfigFields?.put(
            "PAGE_CSP",
            checkPageCsp.flatMap { it.headerPolicy }.map { f ->
                BuildConfigField("String", "\"" + f.asFile.readText() + "\"", "bridge.md §9.4, with frame-ancestors")
            },
        )
    }
}

androidComponents {
    onVariants { variant ->
        val cap = variant.name.replaceFirstChar { it.uppercase() }
        // fullRelease and the rehearsal APK share one Rust build: --release, no features.
        val isRelease = variant.buildType == "release" || variant.buildType == "rehearsal"
        // The testkit APK has test-trust like fullDebug, but in the release profile so that it runs at a
        // normal speed, and for arm64-v8a only: it is for a real phone, and a build for three ABIs would
        // take three times as long for nothing. An explicit -Ptaskdeck.abis still narrows it further.
        val isTestkit = variant.buildType == "kit"
        val rust = tasks.register<CargoNdkTask>("buildRust$cap") {
            group = "build"
            description = "cargo ndk build of libtaskdeck.so for ${variant.name}"
            abis.set(if (isTestkit) packagedAbis.filter { it == "arm64-v8a" }.ifEmpty { packagedAbis } else packagedAbis)
            release.set(isRelease || isTestkit)
            // fullDebug alone carries the test-only trust (device.md §11, plan §3.4); fullRelease and
            // the rehearsal APK pass no feature arguments (BRIDGE-GEN-011: never --no-default-features);
            // the testkit APK passes test-trust, as fullDebug does.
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
