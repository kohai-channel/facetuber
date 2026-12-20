#!/bin/sh
set -e
cd "$1"
if [ ! -d tensorflow ]; then
  git clone --depth 1 --branch v2.19.0 https://github.com/tensorflow/tensorflow.git
fi
cmake -S tensorflow/tensorflow/lite/c -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DTFLITE_C_BUILD_SHARED_LIBS=ON
cmake --build build
