QT += core gui qml quick
CONFIG += c++17
TARGET = netcat
TEMPLATE = app

SOURCES += \
    main.cpp \
    backend.cpp

HEADERS += \
    backend.h

RESOURCES += \
    resources.qrc

android {
    ANDROID_PACKAGE_SOURCE_DIR = $$PWD/android
    ANDROID_ABIS = arm64-v8a
    ANDROID_MIN_SDK_VERSION = 26
    ANDROID_TARGET_SDK_VERSION = 34
    ANDROID_EXTRA_LIBS += $$PWD/../rust-core/jniLibs/arm64-v8a/libnetcat_core.so
    LIBS += -ldl
}
