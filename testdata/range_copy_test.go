package main

type Person struct {
	Name string
	Age  int
}

func main() {
	people := []Person{
		{Name: "Alice", Age: 30},
		{Name: "Bob", Age: 25},
	}

	// Bad: v is a copy; this does not update people[i].Name
	for _, v := range people {
		v.Name = "Unknown"
	}

	// Bad: increment on a copy field has no effect on the original
	for _, v := range people {
		v.Age++
	}

	// Bad: multiple field writes, still copies
	for _, v := range people {
		v.Name = "X"
		v.Age = 0
	}

	// Good: index-based loop modifies the original element
	for i := range people {
		people[i].Name = "Unknown"
	}

	// Good: reading fields of the range variable is fine
	for _, v := range people {
		_ = v.Name
	}

	// Good: only index variable, no value copy involved
	for i := range people {
		_ = people[i].Name
	}
}
