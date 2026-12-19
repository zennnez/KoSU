
# For more information about using CMake with Android Studio, read the
# documentation: https://d.android.com/studio/projects/add-native-code.html

# Sets the minimum version of CMake required to build the native library.
cmake_minimum_required(VERSION 3.18.1)

project("knockout")

find_package(cxx REQUIRED CONFIG)
link_libraries(cxx::cxx)

add_library(knockoutjni
        SHARED
        jni.cc
        ksu.cc
        )

target_include_directories(knockoutjni PRIVATE . ${CMAKE_CURRENT_SOURCE_DIR}/../../../../..)

find_library(log-lib log)

target_link_libraries(knockoutjni ${log-lib})

add_library(knockoutadb SHARED adb.cc)
target_link_libraries(knockoutadb ${log-lib})
