# Keep kotlinx.serialization generated serializers for the app's data models.
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.**

-keep,includedescriptorclasses class org.astralorg.dayzmc.**$$serializer { *; }
-keepclassmembers class org.astralorg.dayzmc.** {
    *** Companion;
}
-keepclasseswithmembers class org.astralorg.dayzmc.** {
    kotlinx.serialization.KSerializer serializer(...);
}
