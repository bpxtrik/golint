package main

var (
	a int8 = 127
	b int8 = 128 // Bad: Overflows int8
	c uint8 = 255
	d uint8 = 256 // Bad: Overflows uint8
	e int8 = 100 + 30 // Bad: 130 overflows int8
	f int8 = 100 - 200 // Bad: -100 is ok, wait, 100-200 = -100, which is ok for int8 (-128 to 127)
	g int8 = 10 * 20 // Bad: 200 overflows int8
)

const (
	h int8 = 127
	i int8 = 127 + 1 // Bad: 128 overflows int8
)

func main() {
	var x int8 = 50 * 3 // Bad: 150 overflows int8
	var y int8 = x * 3
	_ = x
}
