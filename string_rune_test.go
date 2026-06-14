package main

import "fmt"

func main() {
	// --- #36: len on byte-converted string ---

	// Bad: string constructed from bytes; len returns bytes, not rune count.
	b := []byte{0xE6, 0xB1, 0x89} // 汉 in UTF-8 (3 bytes, 1 rune)
	s1 := string(b)
	fmt.Println(len(s1)) // prints 3, not 1

	// Bad: inline byte conversion with len.
	fmt.Println(len(string([]byte{0xE6, 0xB1, 0x89})))

	// Good: len on a plain string literal is fine (documented behaviour).
	s2 := "hello"
	fmt.Println(len(s2))

	// --- #37: indexing a string with a range index variable ---

	// Bad: s[i] returns the byte at position i, not the rune.
	// For "hêllo", position 1 is 0xC3 (first byte of ê), not 'ê'.
	s3 := "hêllo"
	for i := range s3 {
		fmt.Printf("position %d: %c\n", i, s3[i])
	}

	// Bad: same mistake with a var-declared string.
	var s4 string = "hêllo"
	for i := range s4 {
		_ = s4[i]
	}

	// Good: use the value variable r to get the actual rune.
	for i, r := range s3 {
		fmt.Printf("position %d: %c\n", i, r)
	}

	// Good: index-only range over a slice is the correct pattern (rule #30),
	// and does NOT trigger this rule because the slice is not a tracked string var.
	nums := []int{1, 2, 3}
	for i := range nums {
		_ = nums[i]
	}
}
