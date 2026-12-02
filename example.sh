#!/bin/sh

wsm="./strs2tinylut2zeek.wasm"

run_wasi() {
	cat /dev/stdin |
		wasmtime \
			run \
			"${wsm}"
}

input1() {
	echo helo
	echo wrld
	echo hello
	echo world
	echo hello world

	echo helo
	echo helo

	echo wrld
	echo wrld

	echo hello
	echo hello

	echo world
	echo world

	echo hello world
	echo hello world
}

i1len=$(input1 | wc -c | awk '{print $1}')
echo original input"(len=${i1len}):"
input1 | awk '{print NR-1, $0}'
echo

l1len=$(input1 | run_wasi | wc -c | awk '{print $1}')
echo encoded"(len=${l1len}):"
input1 | run_wasi | xxd
echo

echo zstdcat result:
input1 | run_wasi | zstdcat | xxd
echo

echo lut:
input1 | run_wasi | tail --bytes=+9 | head -5
