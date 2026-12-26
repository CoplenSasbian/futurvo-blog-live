cmake_minimum_required(VERSION 3.22)
project(brisk-slider-demo)

find_package(Brisk CONFIG REQUIRED)

add_executable(brisk-slider-demo main.cpp)
target_link_libraries(brisk-slider-demo PRIVATE brisk-widgets brisk-executable)
brisk_target_remove_resources(brisk-slider-demo fonts/default/bold.ttf fonts/default/light.ttf)
brisk_setup_executable(brisk-slider-demo)
