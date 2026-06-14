package main

func main() {
	src := []int{1, 2, 3}

	// Bad: dst is a nil slice, copy copies nothing
	var dst1 []int
	copy(dst1, src)
	_ = dst1

	// Bad: dst has zero length, copy copies nothing
	dst2 := copy(make([]int, 0), src)
	_ = dst2

	// Good: dst has same length as src
	dst3 := make([]int, len(src))
	copy(dst3, src)
	_ = dst3

	// Good: dst is large enough
	dst4 := make([]int, 10)
	copy(dst4, src)
	_ = dst4
}
