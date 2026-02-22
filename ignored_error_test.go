package main

import (
	"errors"
	"fmt"
)

func foo() {}


func bar() (int, error) {
    return 1, errors.New("something went wrong")
}
 
func test_ignore() {
    foo()
    x, _ := bar()
	fmt.Print(x)
}
