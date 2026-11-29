# JNI looks these up by name (bridge.md §11.1, §11.5): the entry points of libtaskdeck.so and the
# key vault's three methods, which JNI_OnLoad finds and Rust calls back.
-keep class app.taskdeck.phone.Native { *; }
-keep class app.taskdeck.phone.KeyVault { *; }

# The platform verifier's Android component, which Rust reaches through JNI by name
# (its README: "Proguard"); the AAR ships no consumer rules.
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }
