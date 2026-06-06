package main

func main() {
	// Bad: no capacity
	s1 := make([]int, 0)
	for i := 0; i < 100; i++ {
		s1 = append(s1, i)
	}

	// Good: with capacity
	s2 := make([]int, 0, 100)
	for i := 0; i < 100; i++ {
		s2 = append(s2, i)
	}

	// Good: non-zero length
	s3 := make([]int, 100)
	for i := 0; i < 100; i++ {
		s3[i] = i
	}
}
