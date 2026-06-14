package main

func main() {
	// Bad: empty slice literal
	s1 := []string{}
	_ = s1

	// Good: nil slice declaration
	var s2 []string
	_ = s2

	// Good: non-empty literal
	s3 := []string{"a", "b"}
	_ = s3

	// Good: make with length
	s4 := make([]string, 0)
	_ = s4
}
