cmake_minimum_required(VERSION 3.21)
project(qt-orders LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 REQUIRED COMPONENTS Widgets)

qt_add_executable(qt-orders WIN32 main.cpp)
target_link_libraries(qt-orders PRIVATE Qt6::Widgets)
