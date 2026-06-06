package main

import "fmt"

type Entity interface {
	ID() string
}

// Bad: using generics just to call a method
func GetID[T Entity](e T) string {
	return e.ID()
}

// Good: using concrete interface
func GetIDConcrete(e Entity) string {
	return e.ID()
}

// Good: returns T, so generics are useful
func Clone[T Entity](e T) T {
	fmt.Println(e.ID())
	return e
}

func main() {
	fmt.Println("Generics test")
}
