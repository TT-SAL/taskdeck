pluginManagement {
    repositories {
        google()
        mavenCentral()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
        // The platform verifier's Android component, vendored (bridge.md §12.4): a
        // Maven layout on disk, so that dependency verification covers it too.
        maven {
            url = uri("vendor/maven")
            content { includeGroup("org.rustls") }
        }
    }
}

rootProject.name = "taskdeck-android"
include(":app")
