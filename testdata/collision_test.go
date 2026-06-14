package main

import (
	"fmt"
	"os"
)

func main() {
	fmt.Println("Hello")

	// Bad: shadowing 'fmt'
	fmt := "not a package"
	println(fmt)

	// Bad: shadowing 'os' via short declaration
	os, err := os.Open("file.txt")
	if err != nil {
		return
	}
	defer os.Close()
}

func foo(fmt string) {
	println(fmt)
}

var os = "global shadow"
