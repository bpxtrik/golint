package main

import "fmt"

func foo(a any) {
	fmt.Println(a)
}

func bar() any {
	return 42
}

func baz(a interface{}) {
	fmt.Println(a)
}

func qux() (int, any) {
	return 1, "error"
}

type MyAny any

var x any
const y any = 10

func shadow() {
	any := 5
	fmt.Println(any)
}
