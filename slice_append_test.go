package main

func main() {
	s := []int{1, 2, 3, 4, 5}

	// Bad: appending to a subslice may modify s's backing array
	a := append(s[:3], 10)
	_ = a

	// Bad: nested subslice append
	b := append(s[1:3], 20)
	_ = b

	// Good: use full slice expression to cap capacity
	c := append(s[:3:3], 10)
	_ = c

	// Good: append to a plain slice
	d := append(s, 30)
	_ = d
}
