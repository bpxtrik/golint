package main

func main() {
	// Bad: checking nil on a slice instead of using len()
	var s1 []string
	if s1 == nil {
		_ = s1
	}

	s2 := []int{}
	if s2 != nil {
		_ = s2
	}

	s3 := make([]byte, 0)
	if s3 == nil {
		_ = s3
	}

	// Good: use len() to check emptiness, works for both nil and empty slices
	var s4 []string
	if len(s4) == 0 {
		_ = s4
	}

	s5 := make([]int, 0)
	if len(s5) == 0 {
		_ = s5
	}
}
