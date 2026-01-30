#!/bin/bash

# Benchmark bonk vs C prime checker

if [ $# -ne 1 ]; then
    echo "Usage: $0 <number>"
    exit 1
fi

NUM=$1

echo "Building C version..."
clang -O3 prime.c -o prime_c

echo "Building bonk version..."
./bonk_compiler/target/release/bonk_compiler bonk/prime.bonk

echo ""
echo "===== BENCHMARK: is_prime($NUM) ====="
echo ""

echo "C version (1000 runs):"
time for i in {1..1000}; do ./prime_c $NUM > /dev/null; done

echo ""
echo "Bonk version (1000 runs):"
time for i in {1..1000}; do ./bonk_compiler/bin/prime $NUM > /dev/null; done

echo ""
echo "===== Single run comparison ====="
echo "C:    $(time ./prime_c $NUM 2>&1 | head -1)"
echo "Bonk: $(time ./bonk_compiler/bin/prime $NUM 2>&1 | head -1)"
echo "C:    $(time ./prime_c $NUM 2>&1 | head -1)"
echo "Bonk: $(time ./bonk_compiler/bin/prime $NUM 2>&1 | head -1)"

# clean up
rm -f prime_c
